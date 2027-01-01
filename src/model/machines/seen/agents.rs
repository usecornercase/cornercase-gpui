use super::{
    Aim, FOLD_BOOT_SINCE, HAND_OFF_BOOT_SINCE, MachinePlace, MachineSeen, ThereId, ThereProject, ThereWorkspace,
};
use crate::cli::{Version, with_boot};
use crate::model::agent_flows::AgentFlows;
use crate::model::sections::loudest;
use crate::model::tree::{self, Item, Node};
use crate::model::{AgentRow, PaneInfo, PaneKey, Placed, Session, Tab, needs_you, status_rank};
use crate::store::args;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum OnServer<'a> {
    Here(u64),
    There(&'a str, ThereId),
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct ThereAgent<'a> {
    pub seen: &'a MachineSeen,
    pub project: &'a ThereProject,
    pub workspace: &'a ThereWorkspace,
    pub tab: &'a Tab<ThereId>,
    pub pane: &'a PaneInfo<ThereId>,
}

#[derive(Debug, Clone)]
pub(crate) struct ThereRow<'a> {
    pub agent: ThereAgent<'a>,
    pub depth: usize,
    pub children: usize,
    pub hidden: Vec<ThereAgent<'a>>,
}

#[derive(Debug, Clone)]
pub(crate) enum SectionRow<'a> {
    Here(AgentRow<'a>),
    There(ThereRow<'a>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PaneAim {
    pub machine: String,
    pub boot: String,
    pub pane: ThereId,
    pub collapse: bool,
}

#[derive(Clone, Copy)]
enum Listed<'a> {
    Here(Placed<'a>),
    There(ThereAgent<'a>),
}

impl<'a> Listed<'a> {
    fn status(self) -> Option<&'a str> {
        match self {
            Self::Here((_, _, pane)) => pane.status.as_deref(),
            Self::There(agent) => agent.pane.status.as_deref(),
        }
    }

    fn item(&self, flows: &AgentFlows) -> Item<OnServer<'a>> {
        match self {
            Self::Here((_, _, pane)) => {
                let item = flows.local(pane);
                Item { key: OnServer::Here(item.key), parent: item.parent.map(OnServer::Here), folded: item.folded }
            }
            Self::There(agent) => {
                let on = |pane| OnServer::There(agent.seen.name.as_str(), pane);
                let (parent, folded) = flows.there(agent.seen, agent.pane);
                Item { key: on(agent.pane.id), parent: parent.map(on), folded }
            }
        }
    }
}

impl ThereAgent<'_> {
    pub(crate) fn place(&self) -> MachinePlace {
        MachinePlace::at(self.seen, self.workspace, Some(self.tab.id))
    }

    fn shown_in(&self, place: &MachinePlace) -> bool {
        place.machine == self.seen.name
            && place.boot == self.seen.boot
            && place.tab == Some(self.tab.id)
            && self.pane.active
    }
}

impl ThereRow<'_> {
    pub(crate) fn fold_aim(&self) -> PaneAim {
        let seen = self.agent.seen;
        PaneAim {
            machine: seen.name.clone(),
            boot: seen.boot.clone(),
            pane: self.agent.pane.id,
            collapse: !self.agent.pane.collapsed,
        }
    }

    pub(crate) fn lit_by(&self, place: &MachinePlace) -> bool {
        self.agent.shown_in(place) || self.hidden.iter().any(|agent| agent.shown_in(place))
    }

    pub(crate) fn attention(&self) -> Option<&str> {
        let statuses = self.hidden.iter().filter_map(|agent| agent.pane.status.as_deref());
        statuses.filter(|status| needs_you(status)).max_by_key(|status| status_rank(Some(status)))
    }
}

impl SectionRow<'_> {
    pub(crate) fn depth(&self) -> usize {
        match self {
            Self::Here(row) => row.depth,
            Self::There(row) => row.depth,
        }
    }

    pub(crate) fn workspace(&self) -> OnServer<'_> {
        match self {
            Self::Here(row) => OnServer::Here(row.workspace),
            Self::There(row) => OnServer::There(row.agent.seen.name.as_str(), row.agent.workspace.id),
        }
    }
}

impl PaneAim {
    fn verb(&self) -> &'static str {
        if self.collapse { "collapse" } else { "expand" }
    }

    pub(crate) fn key(&self) -> String {
        format!("{}:{}:{}", self.machine, self.boot, self.pane.key())
    }

    pub(crate) fn args(&self, release: Option<Version>) -> Vec<String> {
        let command = args(&[self.verb(), "--pane", &self.pane.0.to_string()]);
        if FOLD_BOOT_SINCE.reached_by(release) { with_boot(command, &self.boot) } else { command }
    }

    pub(crate) fn label(&self) -> &'static str {
        if self.collapse { "Collapse" } else { "Expand" }
    }

    pub(crate) fn running(&self) -> String {
        let doing = if self.collapse { "Collapsing" } else { "Expanding" };
        format!("{doing} the agent on {}…", self.machine)
    }

    pub(crate) fn failed(&self, reason: &str) -> String {
        format!("could not {} the agent on {}: {reason}", self.verb(), self.machine)
    }
}

pub(crate) fn sighted_pane<'a>(machines: &'a [MachineSeen], aim: &PaneAim) -> Result<&'a MachineSeen, String> {
    sighted_at(machines, (&aim.machine, &aim.boot), aim.pane)
}

fn sighted_at<'a>(
    machines: &'a [MachineSeen],
    (name, boot): (&str, &str),
    pane: ThereId,
) -> Result<&'a MachineSeen, String> {
    let seen = machines.iter().find(|m| m.name == name).ok_or_else(|| format!("{name} is no longer listed"))?;
    if !seen.linked() {
        return Err(seen.link_note());
    }
    if seen.boot != boot {
        return Err(format!("{name} restarted"));
    }
    if seen.pane(pane).is_some() { Ok(seen) } else { Err(format!("that agent is no longer on {name}")) }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct PaneThere {
    pub machine: String,
    pub boot: String,
    pub pane: ThereId,
}

impl PaneThere {
    pub(crate) fn sighted<'a>(&self, machines: &'a [MachineSeen]) -> Result<&'a MachineSeen, String> {
        sighted_at(machines, (&self.machine, &self.boot), self.pane)
    }

    pub(crate) fn key(&self) -> String {
        format!("{}:{}:{}", self.machine, self.boot, self.pane.key())
    }

    fn on_run(&self, command: Vec<String>, release: Option<Version>) -> Vec<String> {
        if HAND_OFF_BOOT_SINCE.reached_by(release) { with_boot(command, &self.boot) } else { command }
    }

    pub(crate) fn paste_file_args(&self, file: &std::path::Path, release: Option<Version>) -> Vec<String> {
        let command = vec!["paste-file".into(), "--pane".into(), self.pane.0.to_string(), file.display().to_string()];
        self.on_run(command, release)
    }

    pub(crate) fn paste_args(&self, text: &str, release: Option<Version>) -> Vec<String> {
        let paste = serde_json::json!({ "paste": text }).to_string();
        self.on_run(vec!["input".into(), "--pane".into(), self.pane.0.to_string(), paste], release)
    }

    pub(crate) fn send_args(&self, text: String, release: Option<Version>) -> Vec<String> {
        let mut send = args(&["send", "--pane", &self.pane.0.to_string(), "--enter", "--"]);
        send.push(text);
        self.on_run(send, release)
    }
}

fn agents_in<'a>(
    seen: &'a MachineSeen,
    project: &'a ThereProject,
    workspace: &'a ThereWorkspace,
) -> impl Iterator<Item = Listed<'a>> {
    let panes = workspace.tabs.iter().flat_map(|tab| tab.panes.iter().map(move |pane| (tab, pane)));
    panes
        .filter(|(_, pane)| pane.listed())
        .map(move |(tab, pane)| Listed::There(ThereAgent { seen, project, workspace, tab, pane }))
}

fn there_agents<'a>(
    projects: impl Iterator<Item = (&'a MachineSeen, &'a ThereProject)>,
    leaving: &dyn Fn(&Aim) -> bool,
) -> Vec<Listed<'a>> {
    let mut agents = Vec::new();
    for (seen, project) in projects {
        let kept = project.workspaces.iter().filter(|ws| !leaving(&seen.aim_at(ws)));
        agents.extend(kept.flat_map(|ws| agents_in(seen, project, ws)));
    }
    agents
}

fn section_row<'a>(listed: &[Listed<'a>], node: Node) -> SectionRow<'a> {
    let Node { at, depth, children, hidden } = node;
    match listed[at] {
        Listed::Here((workspace, tab, pane)) => SectionRow::Here(AgentRow { pane, workspace, tab, depth, children }),
        Listed::There(agent) => {
            let there = |at: &usize| match listed[*at] {
                Listed::There(agent) => Some(agent),
                Listed::Here(_) => None,
            };
            SectionRow::There(ThereRow { agent, depth, children, hidden: hidden.iter().filter_map(there).collect() })
        }
    }
}

impl Session {
    fn section_listed(&self, order: &[u64], leaving: &dyn Fn(&Aim) -> bool) -> Vec<Listed<'_>> {
        let mut listed = Vec::new();
        for project in order {
            listed.extend(self.placed_agents(&[*project]).into_iter().filter(|(_, _, p)| p.listed()).map(Listed::Here));
            listed.extend(there_agents(self.paired_projects(*project), leaving));
        }
        listed.extend(there_agents(self.alone(), leaving));
        listed
    }

    pub(crate) fn section_agents(
        &self,
        order: &[u64],
        leaving: impl Fn(&Aim) -> bool,
        flows: &AgentFlows,
    ) -> Vec<SectionRow<'_>> {
        let listed = self.section_listed(order, &leaving);
        let items: Vec<_> = listed.iter().map(|agent| agent.item(flows)).collect();
        tree::order(&items).into_iter().map(|node| section_row(&listed, node)).collect()
    }

    pub(crate) fn section_attention<'a>(
        &'a self,
        order: &[u64],
        leaving: impl Fn(&Aim) -> bool,
        flows: &'a AgentFlows,
    ) -> Option<&'a str> {
        let listed = self.section_listed(order, &leaving);
        let attention = |agent: Listed<'a>| {
            let key = match agent {
                Listed::Here((_, _, pane)) => PaneKey::Here(pane.id),
                Listed::There(row) => PaneKey::there(row.seen, row.pane.id),
            };
            flows.get(&key).and_then(|team| team.attention.as_deref()).or_else(|| agent.status())
        };
        loudest(listed.into_iter().filter_map(attention).filter(|s| needs_you(s)))
    }

    pub(crate) fn there_place(&self, agent: &ThereAgent<'_>) -> String {
        let ours = agent.project.paired.and_then(|id| self.projects.iter().find(|project| project.id == id));
        let project = ours.map_or(agent.project.name.as_str(), |project| project.name.as_str());
        let several = agent.project.workspaces.len() > 1;
        if several { format!("{project} › {}", agent.workspace.name) } else { project.to_string() }
    }
}

#[cfg(test)]
mod tests;
