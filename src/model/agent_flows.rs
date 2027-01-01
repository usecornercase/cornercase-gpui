use std::collections::{HashMap, HashSet};

use super::{MachineSeen, PaneInfo, PaneThere, SectionRow, Session, Tab, ThereId, WorkspaceRun};
use crate::cli::{Feature, Has};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum PaneKey {
    Here(u64),
    There(PaneThere),
}

impl PaneKey {
    pub(crate) fn there(seen: &MachineSeen, pane: ThereId) -> Self {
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

impl<Id> PaneInfo<Id> {
    pub(super) fn leads_flow(&self) -> bool {
        self.role.as_deref() == Some("orchestrator")
    }

    pub(super) fn listed(&self) -> bool {
        self.agent.is_some() || self.leads_flow()
    }
}

impl Session {
    pub(crate) fn live_agents(&self) -> impl Iterator<Item = (PaneKey, Option<&str>)> {
        let here = self.tabs().flat_map(|tab| &tab.panes).filter(|pane| pane.listed());
        let there = self.machines.iter().flat_map(|seen| {
            seen.workspaces()
                .flat_map(|ws| &ws.tabs)
                .flat_map(|tab| &tab.panes)
                .filter(|pane| pane.listed())
                .map(|pane| (PaneKey::there(seen, pane.id), pane.conversation.as_deref()))
        });
        here.map(|pane| (PaneKey::Here(pane.id), pane.conversation.as_deref())).chain(there)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Stage {
    Starting,
    Shown,
    Ready,
    Running,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Team {
    pub workspace: PaneKey,
    stage: Stage,
    ticket: u64,
    pub consent: Vec<u64>,
    pub exited_role: Option<String>,
    collapsed: bool,
    caption: Option<String>,
    local_fold: bool,
    pub failed: bool,
    pub attention: Option<String>,
    pub waiting: Option<PaneKey>,
}

impl Team {
    pub(crate) fn is_lead(&self, ws: &super::Workspace, pane: u64) -> bool {
        if self.workspace != PaneKey::Here(ws.id) {
            return false;
        }
        let mut leads = ws.tabs.iter().flat_map(|t| &t.panes).filter(|p| p.leads_flow());
        leads.next().is_some_and(|p| p.id == pane) && leads.next().is_none()
    }

    pub(crate) fn lifetime(&self) -> u64 {
        self.ticket
    }

    pub(crate) fn loading(&self) -> bool {
        !self.failed && self.stage != Stage::Running
    }

    pub(crate) fn summary(&self) -> bool {
        self.collapsed || self.local_fold || self.loading()
    }

    pub(crate) fn title(&self, folded: bool) -> Option<String> {
        if self.loading() {
            return Some("Loading flow…".into());
        }
        if self.failed && folded && self.caption.is_none() {
            return Some("Flow needs attention".into());
        }
        folded.then(|| self.caption.clone()).flatten()
    }

    fn set_fold(&mut self, collapsed: bool) {
        self.collapsed = collapsed;
        if collapsed {
            self.local_fold = false;
        }
    }

    fn observe<Id>(&mut self, lead: &PaneInfo<Id>, members: &[&PaneInfo<Id>], run: Option<&WorkspaceRun>) {
        self.exited_role = run.and_then(|r| r.exited.first()).cloned();
        self.failed = self.exited_role.is_some() || members.iter().any(|p| p.status.as_deref() == Some("failed"));
        self.set_fold(lead.collapsed);
        if self.failed {
            self.stage = Stage::Running;
        } else if lead.agent.is_some() {
            self.stage = match self.stage {
                Stage::Starting => Stage::Ready,
                Stage::Shown => Stage::Running,
                ref stage => stage.clone(),
            };
        }
    }

    fn signals<Id: Copy>(&mut self, members: &[&PaneInfo<Id>], key: &impl Fn(Id) -> PaneKey) {
        let waiting = members.iter().find(|p| p.status.as_deref() == Some("waiting"));
        let consent = |p: &&PaneInfo<Id>| matches!(key(p.id), PaneKey::Here(id) if self.consent.contains(&id));
        let request = members.iter().copied().find(consent);
        self.waiting = request.or(waiting.copied()).map(|p| key(p.id));
        let states = members.iter().filter_map(|p| p.status.as_deref());
        self.attention = states
            .chain(self.failed.then_some("failed"))
            .chain(request.map(|_| "waiting"))
            .filter(|s| super::needs_you(s))
            .max_by_key(|s| super::status_rank(Some(s)))
            .map(str::to_owned);
    }
}

#[derive(Default)]
pub(crate) struct AgentFlows {
    boot: Option<String>,
    machines: HashSet<(String, String)>,
    teams: HashMap<PaneKey, Team>,
    parents: HashMap<PaneKey, PaneKey>,
    next_ticket: u64,
    revision: u64,
    requests: HashSet<(u64, u64)>,
}

fn carries_exit_reports(seen: &MachineSeen) -> bool {
    seen.workspaces().any(|ws| {
        let exited = ws.run.as_ref().is_some_and(|run| !run.exited.is_empty());
        let mut panes = ws.tabs.iter().flat_map(|tab| &tab.panes);
        exited || panes.any(|pane| pane.status.is_some() && pane.since.as_ref().is_some_and(|s| !s.trim().is_empty()))
    })
}

impl AgentFlows {
    pub(crate) fn revision(&self) -> u64 {
        self.revision
    }

    pub(crate) fn reconcile(&mut self, session: &Session) {
        let baseline = self.boot.as_ref() != Some(&session.boot);
        if baseline {
            self.boot = Some(session.boot.clone());
            self.teams.clear();
            self.requests.clear();
            self.machines.clear();
        }
        let mut previous = std::mem::take(&mut self.teams);
        self.parents.clear();
        let reports_exits = Feature::FlowExits.on(session.release()) == Has::Yes;
        for ws in session.projects.iter().flat_map(|p| &p.workspaces) {
            let group = Group {
                workspace: ws.id,
                branch: ws.branch.as_deref(),
                tabs: &ws.tabs,
                run: ws.run.as_ref(),
                reports_exits,
                key: PaneKey::Here,
            };
            self.observe(&group, &mut previous, baseline);
        }
        self.observe_machines(&session.machines, &mut previous, reports_exits);
        self.drop_seen_requests(session);
    }

    fn observe_machines(&mut self, linked: &[MachineSeen], previous: &mut HashMap<PaneKey, Team>, relay_exits: bool) {
        let mut machines = HashSet::new();
        for seen in linked {
            let identity = (seen.name.clone(), seen.boot.clone());
            let first = !self.machines.contains(&identity);
            machines.insert(identity);
            let reports_exits = first && relay_exits && carries_exit_reports(seen);
            for ws in seen.workspaces() {
                let group = Group {
                    workspace: ws.id,
                    branch: ws.branch.as_deref(),
                    tabs: &ws.tabs,
                    run: ws.run.as_ref(),
                    reports_exits,
                    key: |id| PaneKey::there(seen, id),
                };
                self.observe(&group, previous, first);
            }
        }
        self.machines = machines;
    }

    fn drop_seen_requests(&mut self, session: &Session) {
        self.requests.retain(|(workspace, id)| {
            session
                .workspace(*workspace)
                .is_none_or(|(_, ws)| ws.tabs.iter().all(|t| t.panes.iter().all(|p| p.id != *id)))
        });
    }

    fn observe<Id: Copy + Eq>(
        &mut self,
        group: &Group<'_, Id, impl Fn(Id) -> PaneKey>,
        previous: &mut HashMap<PaneKey, Team>,
        baseline: bool,
    ) {
        let panes = group.tabs.iter().flat_map(|tab| &tab.panes);
        let mut roots = panes.clone().filter(|p| p.leads_flow());
        let Some(lead) = roots.next() else { return };
        if roots.next().is_some() {
            return;
        }
        let key = (group.key)(lead.id);
        let workspace = (group.key)(group.workspace);
        let members: Vec<_> = panes.filter(|pane| pane.role.is_some()).collect();
        let prior = previous.remove(&key).filter(|old| old.workspace == workspace);
        let mut team = prior.unwrap_or_else(|| {
            self.next_ticket += 1;
            let survivors = baseline && !group.reports_exits && members.iter().any(|p| p.agent.is_some());
            let stage = match (baseline, lead.agent.is_some() || survivors) {
                (_, false) => Stage::Starting,
                (true, true) => Stage::Running,
                (false, true) => Stage::Ready,
            };
            Team::new(workspace, stage, self.next_ticket)
        });
        if team.caption.is_none() {
            team.caption = group.branch.filter(|s| !s.trim().is_empty()).map(str::to_owned);
        }
        team.observe(lead, &members, group.run);
        if lead.agent.is_some() {
            team.consent.clear();
        } else {
            self.follow_consent(&mut team, &members, &group.key, group.run);
        }
        team.signals(&members, &group.key);
        for pane in members {
            if pane.id != lead.id && pane.parent.is_none() && group.run.is_some() {
                self.parents.insert((group.key)(pane.id), key.clone());
            }
        }
        self.teams.insert(key, team);
    }

    pub(crate) fn consent(&mut self, session: &Session, workspace: u64, panes: &[u64]) {
        if panes.is_empty() {
            return;
        }
        self.requests.extend(panes.iter().map(|&id| (workspace, id)));
        self.reconcile(session);
        self.revision += 1;
    }

    fn follow_consent<Id: Copy>(
        &self,
        team: &mut Team,
        members: &[&PaneInfo<Id>],
        key: &impl Fn(Id) -> PaneKey,
        run: Option<&WorkspaceRun>,
    ) {
        let PaneKey::Here(workspace) = team.workspace else { return };
        let previous = std::mem::take(&mut team.consent);
        for pane in members {
            let PaneKey::Here(id) = key(pane.id) else { continue };
            let asked = self.requests.contains(&(workspace, id));
            let exited = run.zip(pane.role.as_ref()).is_some_and(|(r, role)| r.exited.contains(role));
            let finished = matches!(pane.status.as_deref(), Some("working" | "done" | "failed"));
            if (asked || previous.contains(&id)) && !exited && !finished {
                team.consent.push(id);
            }
        }
    }

    pub(crate) fn summary(&self, key: &PaneKey) -> Option<&Team> {
        self.get(key).filter(|team| team.summary())
    }

    pub(crate) fn show_members(&self, key: &PaneKey) -> bool {
        self.get(key).is_some_and(|team| team.summary() || team.exited_role.is_some())
    }

    pub(crate) fn loading_ticket(&self, key: &PaneKey) -> Option<u64> {
        self.get(key).filter(|team| matches!(team.stage, Stage::Starting | Stage::Ready)).map(|team| team.ticket)
    }

    pub(crate) fn get(&self, key: &PaneKey) -> Option<&Team> {
        self.teams.get(key)
    }

    pub(crate) fn loading(&self, key: &PaneKey) -> bool {
        self.get(key).is_some_and(Team::loading)
    }

    pub(crate) fn menu_available(&self, key: &PaneKey) -> bool {
        self.get(key).is_none_or(|team| !team.loading() || !team.consent.is_empty())
    }

    pub(crate) fn status<'a>(&'a self, key: &PaneKey, own: Option<&'a str>) -> Option<&'a str> {
        let Some(team) = self.summary(key) else { return own };
        team.attention.as_deref().or(own)
    }

    pub(crate) fn target(&self, key: &PaneKey, workspace: u64) -> Option<(&'static str, u64)> {
        let team = self.summary(key)?;
        if let Some(PaneKey::Here(id)) = team.waiting {
            return Some(("pane", id));
        }
        (team.loading() || team.failed).then_some(("workspace", workspace))
    }

    pub(crate) fn details(&self, key: &PaneKey, line: String) -> String {
        let Some(team) = self.get(key) else { return line };
        let alert = team.summary() && team.waiting.is_some();
        let problem = team.summary() && team.failed;
        let mut parts = Vec::new();
        if alert {
            parts.push("Waiting for you".to_owned());
        }
        if let Some(role) = &team.exited_role {
            parts.push(format!("Flow needs attention · {role} exited"));
        } else if problem {
            parts.push("Flow needs attention".into());
        }
        if !line.is_empty() {
            parts.push(line);
        }
        parts.join(" · ")
    }

    pub(crate) fn sync_fold(&mut self, pane: &PaneInfo) {
        if let Some(team) = self.teams.get_mut(&PaneKey::Here(pane.id)) {
            team.set_fold(pane.collapsed);
        }
    }

    pub(crate) fn action_fold(&self, key: &PaneKey, collapsed: bool) -> bool {
        collapsed || self.get(key).is_some_and(|team| team.local_fold)
    }

    pub(crate) fn folded(&self, key: &PaneKey, collapsed: bool) -> bool {
        collapsed || self.held(key)
    }

    pub(crate) fn held(&self, key: &PaneKey) -> bool {
        self.get(key).is_some_and(|team| team.local_fold || team.loading())
    }

    pub(crate) fn expand(&mut self, key: &PaneKey) -> bool {
        let Some(team) = self.teams.get_mut(key) else { return false };
        if !team.local_fold || !matches!(team.stage, Stage::Ready | Stage::Running) {
            return false;
        }
        team.local_fold = false;
        self.revision += 1;
        true
    }

    pub(crate) fn after_paint(&mut self, ticket: u64) -> bool {
        let Some(team) = self.teams.values_mut().find(|t| t.ticket == ticket) else { return false };
        if team.stage == Stage::Starting {
            team.stage = Stage::Shown;
        }
        if team.stage != Stage::Ready {
            return false;
        }
        team.stage = Stage::Running;
        self.revision += 1;
        true
    }

    pub(super) fn local(&self, pane: &PaneInfo) -> super::tree::Item<u64> {
        let key = PaneKey::Here(pane.id);
        let parent = match self.parents.get(&key) {
            Some(PaneKey::Here(id)) => Some(*id),
            _ => pane.parent,
        };
        super::tree::Item { key: pane.id, parent, folded: self.folded(&key, pane.collapsed) }
    }

    pub(crate) fn there(&self, seen: &MachineSeen, pane: &PaneInfo<ThereId>) -> (Option<ThereId>, bool) {
        let key = PaneKey::there(seen, pane.id);
        let parent = match self.parents.get(&key) {
            Some(PaneKey::There(aim)) => Some(aim.pane),
            _ => pane.parent,
        };
        (parent, self.folded(&key, pane.collapsed))
    }
}

struct Group<'a, Id, F> {
    workspace: Id,
    branch: Option<&'a str>,
    tabs: &'a [Tab<Id>],
    run: Option<&'a WorkspaceRun>,
    reports_exits: bool,
    key: F,
}

impl Team {
    fn new(workspace: PaneKey, stage: Stage, ticket: u64) -> Self {
        Self {
            workspace,
            local_fold: stage != Stage::Running,
            stage,
            ticket,
            consent: Vec::new(),
            exited_role: None,
            collapsed: false,
            caption: None,
            failed: false,
            attention: None,
            waiting: None,
        }
    }
}

#[cfg(test)]
mod tests;
