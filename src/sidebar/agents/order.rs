use std::collections::{HashMap, HashSet};

use crate::model::{MachineSeen, PaneThere, SectionRow, Session, ThereId};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) enum PaneKey {
    Here(u64),
    There(PaneThere),
}

impl PaneKey {
    fn there(seen: &MachineSeen, pane: ThereId) -> Self {
        Self::There(PaneThere { machine: seen.name.clone(), boot: seen.boot.clone(), pane })
    }
}

impl From<&SectionRow<'_>> for PaneKey {
    fn from(row: &SectionRow<'_>) -> Self {
        match row {
            SectionRow::Here(row) => Self::Here(row.pane.id),
            SectionRow::There(row) => Self::there(row.agent.seen, row.agent.pane.id),
        }
    }
}

#[derive(Default)]
pub(crate) struct AgentOrder {
    boot: String,
    saved: HashMap<Option<PaneKey>, Vec<PaneKey>>,
    revision: u64,
}

impl AgentOrder {
    pub(crate) fn revision(&self) -> u64 {
        self.revision
    }

    pub(crate) fn reconcile(&mut self, session: &Session) {
        let changed = if self.boot == session.boot {
            !self.saved.is_empty() && self.prune(session)
        } else {
            self.boot.clone_from(&session.boot);
            let changed = !self.saved.is_empty();
            self.saved.clear();
            changed
        };
        self.revision += u64::from(changed);
    }

    fn prune(&mut self, session: &Session) -> bool {
        let live = live_keys(session);
        let mut changed = false;
        self.saved.retain(|parent, siblings| {
            let count = siblings.len();
            siblings.retain(|key| live.contains(key));
            let keep = parent.as_ref().is_none_or(|key| live.contains(key)) && !siblings.is_empty();
            changed |= !keep || siblings.len() != count;
            keep
        });
        changed
    }

    pub(super) fn project(&self, boot: &str, rows: &[SectionRow<'_>]) -> Projection {
        let mut list = Projection::new(boot, rows.len());
        let mut path = Vec::new();
        for (at, row) in rows.iter().enumerate() {
            path.truncate(row.depth());
            let parent = path.last().copied();
            let key = PaneKey::from(row);
            list.indices.insert(key.clone(), at);
            list.keys.push(key);
            list.parents.push(parent);
            list.siblings.entry(parent).or_default().push(at);
            path.push(at);
        }
        if self.boot == boot {
            list.apply(&self.saved);
        }
        list.walk(None);
        list
    }

    pub(super) fn move_agent(&mut self, list: &Projection, source: &Source, target: &PaneKey) -> bool {
        if self.boot != list.boot {
            return false;
        }
        let Some(landing) = list.landing(source, target) else { return false };
        let parent = list.parents[landing.source];
        let mut siblings = list.siblings[&parent].clone();
        let moved = siblings.remove(landing.from);
        siblings.insert(landing.to, moved);
        let visible: Vec<_> = siblings.into_iter().map(|at| list.key(at)).collect();
        let saved = self.saved.entry(parent.map(|at| list.key(at).clone())).or_default();
        *saved = retain_hidden_slots(saved, &visible);
        self.revision += 1;
        true
    }
}

fn retain_hidden_slots(saved: &[PaneKey], visible: &[&PaneKey]) -> Vec<PaneKey> {
    let shown: HashSet<_> = visible.iter().copied().collect();
    let mut reordered = visible.iter().copied();
    let mut merged: Vec<_> = saved
        .iter()
        .map(|key| if shown.contains(key) { reordered.next().unwrap_or(key) } else { key })
        .cloned()
        .collect();
    merged.extend(reordered.cloned());
    merged
}

fn live_keys(session: &Session) -> HashSet<PaneKey> {
    let here = session.tabs().flat_map(|tab| &tab.panes).filter(|pane| pane.agent.is_some());
    let there = session.machines.iter().flat_map(|seen| {
        seen.workspaces()
            .flat_map(|ws| &ws.tabs)
            .flat_map(|tab| &tab.panes)
            .filter(|pane| pane.agent.is_some())
            .map(|pane| PaneKey::there(seen, pane.id))
    });
    here.map(|pane| PaneKey::Here(pane.id)).chain(there).collect()
}

pub(super) struct Source {
    boot: String,
    key: PaneKey,
    parent: Option<PaneKey>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Edge {
    Before(usize),
    After { target: usize, last: usize },
}

pub(super) struct Landing {
    source: usize,
    from: usize,
    to: usize,
    pub(super) edge: Edge,
}

pub(super) struct Projection {
    boot: String,
    keys: Vec<PaneKey>,
    indices: HashMap<PaneKey, usize>,
    parents: Vec<Option<usize>>,
    siblings: HashMap<Option<usize>, Vec<usize>>,
    last: Vec<usize>,
    pub(super) rows: Vec<usize>,
}

impl Projection {
    fn new(boot: &str, len: usize) -> Self {
        Self {
            boot: boot.into(),
            keys: Vec::with_capacity(len),
            indices: HashMap::with_capacity(len),
            parents: Vec::with_capacity(len),
            siblings: HashMap::new(),
            last: vec![0; len],
            rows: Vec::with_capacity(len),
        }
    }

    fn apply(&mut self, saved: &HashMap<Option<PaneKey>, Vec<PaneKey>>) {
        for (parent, siblings) in &mut self.siblings {
            let key = parent.map(|at| self.keys[at].clone());
            let Some(saved) = saved.get(&key) else { continue };
            let rank: HashMap<_, _> = saved.iter().enumerate().map(|(rank, key)| (key, rank)).collect();
            siblings.sort_by_key(|at| rank.get(&self.keys[*at]).copied().unwrap_or(usize::MAX));
        }
    }

    fn walk(&mut self, parent: Option<usize>) {
        let Some(siblings) = self.siblings.get(&parent) else { return };
        for index in 0..siblings.len() {
            let at = self.siblings[&parent][index];
            self.rows.push(at);
            self.walk(Some(at));
            self.last[at] = self.rows.last().copied().unwrap_or(at);
        }
    }

    pub(super) fn key(&self, at: usize) -> &PaneKey {
        &self.keys[at]
    }

    pub(super) fn source(&self, at: usize) -> Source {
        Source { boot: self.boot.clone(), key: self.keys[at].clone(), parent: self.parent_key(at).cloned() }
    }

    fn parent_key(&self, at: usize) -> Option<&PaneKey> {
        self.parents[at].map(|parent| &self.keys[parent])
    }

    pub(super) fn landing(&self, source: &Source, key: &PaneKey) -> Option<Landing> {
        if source.boot != self.boot || &source.key == key {
            return None;
        }
        let (&source_at, &target) = (self.indices.get(&source.key)?, self.indices.get(key)?);
        let parent = self.parents[source_at];
        if parent != self.parents[target] || source.parent.as_ref() != self.parent_key(source_at) {
            return None;
        }
        let siblings = self.siblings.get(&parent)?;
        let from = siblings.iter().position(|&at| at == source_at)?;
        let to = siblings.iter().position(|&at| at == target)?;
        let edge = if from < to { Edge::After { target, last: self.last[target] } } else { Edge::Before(target) };
        Some(Landing { source: source_at, from, to, edge })
    }
}

#[cfg(test)]
mod tests;
