use std::collections::BTreeSet;

use gpui::{App, Context, Pixels, Point, SharedString, Window};

use super::actions::{into_group, ungroup};
use super::look::Look;
use super::workspace::plural;
use super::{Fold, Target, cmd, forms};
use crate::app::{Conn, Root};
use crate::cli::{self, Version};
use crate::context_menu::{Entry, act, act_busy, danger, item, resting, submenu};
use crate::dialogs;
use crate::model::agent_flows::{AgentFlows, Team};
use crate::model::bots::Making;
use crate::model::machines::seen::ACTS_BOOT_SINCE;
use crate::model::{PaneInfo, PaneKey, Project, PullRequest, Reopen, Session, Workspace};
use crate::panels::PanelKind;
use crate::panels::files::open::{self, Found, Opening};
use crate::panels::flows::{FlowStart, start_flow};
use crate::panels::plugins::{Group, Run, Spot, run_action};
use crate::panels::worktrees::{self, Whose, WorktreeRow};
use crate::platform::Os;
use crate::store::{self, Busy, Choices, ToastKind};
use crate::ui;

const IMPORT_VS_CODE: &str = "Import VS Code workspace…";

fn rename_item(label: &str, target: Target) -> Entry {
    item(label.to_string(), move |this, window, cx| this.start_rename(target, window, cx))
}

pub(crate) fn mark_label(pending: bool) -> &'static str {
    if pending { "Mark as reviewed" } else { "Mark as pending review" }
}

fn fold_item(fold: Fold, collapsed: bool) -> Entry {
    item(if collapsed { "Expand" } else { "Collapse" }, move |this, _, _| this.set_folded(fold, !collapsed))
}

fn opening_item(found: &Found, path: &str) -> Entry {
    let opening = Opening::folder(found, path);
    item(open::opener_label(found.0, true), move |_, _, cx| {
        let opening = opening.clone();
        store::run_local(cx, opening.busy(), move || opening.run());
    })
}

fn open_in_item(path: &str, openers: &[Found]) -> Option<Entry> {
    let mut items: Vec<Entry> = open::for_folders(openers).map(|found| opening_item(found, path)).collect();
    if items.len() > 1 { Some(submenu("Open in…", items)) } else { items.pop() }
}

fn copy_item(label: &'static str, text: String, toast: String) -> Entry {
    item(label, move |this, _, cx| {
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(text.clone()));
        let toast = toast.clone();
        this.store.update(cx, |s, cx| s.toast(toast, ToastKind::Info, cx));
    })
}

pub(super) fn folder_items(path: &str, openers: &[Found], here: bool) -> Vec<Entry> {
    let copy = copy_item("Copy path", path.to_string(), format!("Copied {}", ui::home_relative(path)));
    let open_in = open_in_item(path, openers).filter(|_| here);
    open_in.into_iter().chain([copy]).collect()
}

pub(crate) fn copy_path_item(machine: &str, path: &str) -> Entry {
    let (machine, path) = (machine.to_string(), path.to_string());
    item("Copy path", move |this, _, cx| {
        this.store.update(cx, |s, cx| s.copy_from(path.clone(), &machine, cx));
    })
}

pub(crate) fn path_items(path: &str, openers: &[Found]) -> Vec<Entry> {
    folder_items(path, openers, cli::host().is_none())
}

fn panel_item(label: &'static str, kind: PanelKind, focus: Option<(&'static str, u64)>) -> Entry {
    item(label, move |this, _, cx| {
        this.store.update(cx, |s, cx| {
            if let Some((what, id)) = focus {
                s.focus(what, id);
            }
            s.open(kind, cx);
        });
    })
}

fn project_sheet_item(label: &'static str, kind: PanelKind, project: u64) -> Entry {
    item(label, move |this, _, cx| this.store.update(cx, |s, cx| s.open_on_project(kind, project, cx)))
}

fn command_item(label: impl Into<SharedString>, args: Vec<String>) -> Entry {
    item(label, move |this, _, _| this.own.queue.cmd(args.clone()))
}

fn new_workspace_item(project: Option<u64>) -> Entry {
    item("New workspace…", move |_, window, cx| dialogs::new_workspace(project, window, cx))
}

fn start_flow_item(project: Option<u64>) -> Entry {
    item("Start a flow…", move |_, window, cx| start_flow(FlowStart::in_project(project), window, cx))
}

pub(super) const NEW_BOT_ENTRY: &str = "New bot…";

pub(super) fn projects_menu(making: Option<&Making>) -> Vec<Entry> {
    let mut entries = vec![
        item("Open project…", Root::open_project),
        item("New group…", |_, window, cx| forms::new_group(None, window, cx)),
    ];
    match making {
        Some(Making::Offered) => entries.push(item(NEW_BOT_ENTRY, |_, window, cx| dialogs::new_bot(window, cx))),
        Some(Making::Here(why)) => entries.extend([resting(why.clone()), resting(NEW_BOT_ENTRY)]),
        Some(Making::Server(_)) | None => {}
    }
    entries.extend([
        Entry::Separator,
        item(IMPORT_VS_CODE, |_, window, cx| Root::import_code_workspace(None, window, cx)),
    ]);
    entries
}

pub(super) fn projects_tip(making: Option<&Making>) -> &'static str {
    match making {
        Some(Making::Offered) => "Open a project, add a group or make a bot",
        _ => "Open a project or add a group",
    }
}

pub(super) fn run_item(run: Run) -> Entry {
    item(run.title().to_string(), move |_, _, cx| run_action(&run, cx, |_, _| {}))
}

fn plugin_items(groups: Vec<Group>) -> Vec<Entry> {
    groups
        .into_iter()
        .flat_map(|group| {
            let name = [Entry::Separator, Entry::Heading(group.name.into())];
            name.into_iter().chain(group.runs.into_iter().map(run_item))
        })
        .collect()
}

fn spot_of(target: Target) -> Option<Spot> {
    match target {
        Target::Group(_) => None,
        Target::Project(id) => Some(Spot::Project(id)),
        Target::Workspace(id) => Some(Spot::Workspace(id)),
        Target::Tab(id) => Some(Spot::Tab(id)),
    }
}

fn group_menu(session: &Session, id: u64) -> Vec<Entry> {
    let Some(group) = session.groups.iter().find(|g| g.id == id) else { return Vec::new() };
    let target = Target::Group(id);
    let (name, style_name) = (group.name.clone(), group.name.clone());
    let count = session.projects.iter().filter(|p| p.group == Some(id)).count();
    vec![
        item("Add project…", move |_, window, cx| Root::open_project_into(Some(id), window, cx)),
        item(IMPORT_VS_CODE, move |_, window, cx| Root::import_code_workspace(Some(id), window, cx)),
        Entry::Separator,
        rename_item("Rename group", target),
        item("Icon and colour…", move |_, window, cx| forms::group_style(id, style_name.clone(), window, cx)),
        fold_item(Fold::Group(id), group.collapsed),
        Entry::Separator,
        danger("Delete group…", move |_, window, cx| forms::delete_group(id, name.clone(), count, window, cx)),
    ]
}

fn move_to_group_items(session: &Session, project: &Project) -> Vec<Entry> {
    let id = project.id;
    let mut groups: Vec<Entry> = session
        .groups
        .iter()
        .filter(|g| Some(g.id) != project.group)
        .map(|g| command_item(format!("{} {}", g.icon.clone().unwrap_or_default(), g.name), into_group(id, g.id)))
        .collect();
    if project.group.is_some() {
        groups.push(command_item("No group", ungroup(id)));
    }
    groups.push(Entry::Separator);
    groups.push(item("New group…", move |_, window, cx| forms::new_group(Some(id), window, cx)));
    groups
}

fn project_menu(session: &Session, id: u64, openers: &[Found]) -> Vec<Entry> {
    let Some(project) = session.projects.iter().find(|p| p.id == id) else { return Vec::new() };
    let target = Target::Project(id);
    let name = project.name.clone();
    let mut entries = vec![
        new_workspace_item(Some(id)),
        start_flow_item(Some(id)),
        act_busy("Start agent here", dialogs::starting(""), dialogs::start_in(&["--project", &id.to_string()])),
        Entry::Separator,
        rename_item("Rename project", target),
        submenu("Move to group", move_to_group_items(session, project)),
        fold_item(Fold::Project(id), project.collapsed),
        Entry::Separator,
    ];
    entries.extend(path_items(&project.path, openers));
    entries.push(project_sheet_item("Worktrees…", PanelKind::Worktrees, id));
    entries.push(project_sheet_item("Project settings…", PanelKind::Settings, id));
    entries.push(Entry::Separator);
    entries.push(danger("Close project…", move |_, window, cx| {
        dialogs::confirm(
            dialogs::Question::new(
                format!("Close the project {name}?"),
                "Every shell in it stops, agents included. Its folder and worktrees stay on disk.",
                "Close project",
                cmd(&["close", "--project", &id.to_string()]),
            )
            .busy(Busy::new(format!("close-project:{id}"), format!("Closing {name}…"))),
            window,
            cx,
        );
    }));
    entries
}

fn pull_request_item(workspace: u64, pr: &PullRequest) -> Entry {
    item(format!("{}…", pr.heading()), move |_, window, cx| dialogs::pull_request(workspace, window, cx))
}

fn merge_check_item(workspace: u64) -> Entry {
    item("Merge check…", move |_, window, cx| dialogs::merge_check(workspace, window, cx))
}

fn close_workspace_item(ws: &Workspace) -> Entry {
    let (id, name) = (ws.id, ws.name.clone());
    let label = if ws.worktree { "Close its tabs…" } else { "Close workspace…" };
    let message = if ws.worktree {
        "Every tab in it stops, agents included. The worktree stays on disk and listed."
    } else {
        "Every tab in it stops, agents included. Its folder stays on disk."
    };
    danger(label, move |_, window, cx| {
        dialogs::confirm(
            dialogs::Question::new(
                format!("Close {name}?"),
                message,
                "Close",
                cmd(&["close", "--workspace", &id.to_string()]),
            )
            .busy(Busy::new(format!("close-workspace:{id}"), format!("Closing {name}…"))),
            window,
            cx,
        );
    })
}

fn ask_item(label: String, question: impl Fn() -> dialogs::Question + 'static) -> Entry {
    danger(label, move |_, window, cx| dialogs::confirm(question(), window, cx))
}

fn context_item(pane: &PaneInfo) -> Option<Entry> {
    let id = pane.id;
    let offered = pane.agent.is_some();
    offered.then(|| item(dialogs::VIEW_CONTEXT, move |_, window, cx| dialogs::view_context(id, window, cx)))
}

fn agent_items(ws: &Workspace) -> Vec<Entry> {
    let mut entries = Vec::new();
    if !ws.agent_rows().is_empty() {
        let (ws_id, name) = (ws.id, ws.name.clone());
        entries.push(danger("Close its agents…", move |_, _, cx| forms::close_agents(ws_id, name.clone(), cx)));
    }
    entries.extend(ws.reopen().map(|reopen| reopen_item(ws, reopen)));
    entries.extend(forget_item(ws));
    entries
}

fn reopen_item(ws: &Workspace, reopen: Reopen) -> Entry {
    let (id, name) = (ws.id, ws.name.clone());
    item(reopen.label(), move |this, _, cx| this.store.update(cx, |s, cx| s.reopen_agents(id, &name, cx)))
}

fn forget_item(ws: &Workspace) -> Option<Entry> {
    let n = ws.closed_agents.filter(|n| *n > 0)?;
    let (ids, name) = (ws.id.to_string(), ws.name.clone());
    Some(ask_item(format!("Forget {}…", plural(n, "closed agent")), move || {
        dialogs::Question::new(
            format!("Forget the closed agents of {name}?"),
            "They can no longer be reopened from here; their conversations stay with each agent.",
            "Forget",
            cmd(&["agents", "forget", "--workspace", &ids, "--yes"]),
        )
        .busy(Busy::new(format!("forget:{ids}"), format!("Forgetting the closed agents of {name}…")))
    }))
}

fn setup_args(workspace: u64) -> Vec<String> {
    cmd(&["setup", "--workspace", &workspace.to_string(), "--json", "--focus"])
}

fn run_setup(root: &mut Root, workspace: u64, name: &str, cx: &mut Context<Root>) {
    let busy = Busy::new(store::setup_key(workspace), format!("Running the setup of {name}…"));
    let args = root.store.read(cx).with_view(setup_args(workspace));
    store::run_busy(cx, busy, args, |this: &mut Root, result, cx| {
        if let Err(e) = result {
            this.say(&cli::reason(&e), cx);
        }
    });
}

fn run_setup_item(session: &Session, project: &Project, ws: &Workspace, look: &Look) -> Option<Entry> {
    let has_setup = look.has_setup(project, session.home.as_deref());
    let offered = ws.worktree && ws.setup.as_deref() != Some("running") && has_setup;
    let (id, name) = (ws.id, ws.name.clone());
    offered.then(|| item("Run setup", move |this, _, cx| run_setup(this, id, &name, cx)))
}

fn remove_worktree_item(ws: &Workspace) -> Option<Entry> {
    let row = WorktreeRow { whose: Whose::Here, path: ws.path.clone(), name: ws.name.clone() };
    ws.worktree
        .then(|| danger("Remove worktree…", move |_, window, cx| worktrees::remove_worktree(row.clone(), window, cx)))
}

fn workspace_menu(session: &Session, id: u64, openers: &[Found], look: &Look) -> Vec<Entry> {
    let Some((project, ws)) = session.workspace(id) else { return Vec::new() };
    let ids = id.to_string();
    let mut entries = vec![
        act("New tab here", cmd(&["new-tab", "--workspace", &ids, "--focus"])),
        act_busy("Start agent here", dialogs::starting(""), dialogs::start_in(&["--workspace", &ids])),
    ];
    entries.extend(agent_items(ws));
    entries.push(Entry::Separator);
    entries.push(rename_item("Rename workspace", Target::Workspace(id)));
    entries.extend(ws.pull_request.as_ref().map(|pr| pull_request_item(id, pr)));
    entries.extend(ws.branch.is_some().then(|| merge_check_item(id)));
    if ws.runs_flow() {
        entries.push(panel_item("View flow", PanelKind::Flow, Some(("workspace", id))));
    }
    if !ws.agent_rows().is_empty() {
        entries.push(fold_item(Fold::Workspace(id), ws.collapsed));
    }
    entries.push(Entry::Separator);
    entries.extend(path_items(&ws.path, openers));
    entries.push(panel_item("Ports…", PanelKind::Ports, Some(("workspace", id))));
    entries.extend(run_setup_item(session, project, ws, look));
    entries.push(Entry::Separator);
    entries.extend(remove_worktree_item(ws));
    if !ws.tabs.is_empty() || !ws.worktree {
        entries.push(close_workspace_item(ws));
    }
    entries
}

fn show_request(session: &Session, workspace: u64, pane: u64) -> Option<Entry> {
    let role = session.pane(pane)?.role.clone()?;
    let boot = session.boot.clone();
    Some(item(format!("Show {role}"), move |this, _, cx| {
        let view = this.session.as_ref().filter(|s| s.boot == boot);
        let current = view.and_then(|s| s.workspace(workspace)).into_iter().flat_map(|(_, ws)| &ws.tabs);
        if current.flat_map(|t| &t.panes).any(|p| p.id == pane && p.role.as_ref() == Some(&role)) {
            this.focus_item("pane", pane);
        } else {
            this.say("That flow role is no longer available", cx);
        }
    }))
}

const FLOW_CHANGED: &str = "The flow has changed. Open its menu again.";
const FLOW_GONE: &str = "Reconnect to the flow before trying again.";

fn recovery_requirement(release: Option<Version>) -> String {
    format!("Flow recovery needs {}", cli::newer_here(ACTS_BOOT_SINCE, release, Os::CURRENT))
}

#[derive(Clone)]
struct Recovery {
    boot: String,
    workspace: u64,
    pane: u64,
    ticket: u64,
    role: String,
    exits: BTreeSet<String>,
    reopen: Option<Reopen>,
}

struct LiveFlow<'a> {
    session: Option<&'a Session>,
    flows: &'a AgentFlows,
    release: Option<Version>,
    view: Option<u64>,
    choice: u64,
    local: bool,
}

type FocusReply = (u64, anyhow::Result<String>);

#[derive(Default)]
pub(crate) struct FlowFocus {
    serial: u64,
    awaiting: BTreeSet<u64>,
    pending: Option<PendingFlow>,
}

struct PendingFlow {
    target: Recovery,
    view: u64,
    choice: u64,
    projection: Option<u64>,
}

impl PendingFlow {
    fn ready(&self, live: &LiveFlow<'_>) -> Result<Option<PanelKind>, &'static str> {
        self.target.validate(live)?;
        let session = live.session.ok_or(FLOW_GONE)?;
        let view = session.view.as_ref().ok_or(FLOW_GONE)?;
        if live.view != Some(self.view) || view.id != self.view {
            return Err(FLOW_GONE);
        }
        let Some(projection) = self.projection else { return Ok(None) };
        if view.projection < projection {
            return Ok(None);
        }
        if view.projection > projection || session.shown().workspace != Some(self.target.workspace) {
            return Err(FLOW_CHANGED);
        }
        Ok(live.local.then_some(PanelKind::Flow))
    }
}

fn focus_projection(reply: anyhow::Result<String>) -> Result<u64, String> {
    let output = reply.map_err(|error| cli::reason(&error))?;
    serde_json::from_str::<serde_json::Value>(&output)
        .ok()
        .and_then(|value| value["projection"].as_u64())
        .ok_or_else(|| "The focus reply has no valid view projection.".into())
}

impl FlowFocus {
    pub(crate) fn cancel(&mut self) {
        self.pending = None;
    }

    fn enqueue(&mut self, target: &Recovery, view: u64, choices: &Choices, send: impl FnOnce(u64)) {
        self.serial += 1;
        self.awaiting.insert(self.serial);
        send(self.serial);
        self.pending = Some(PendingFlow { target: target.clone(), view, choice: choices.current(), projection: None });
    }

    fn receive(&mut self, (serial, result): FocusReply) -> Result<bool, String> {
        if !self.awaiting.remove(&serial) {
            return Ok(false);
        }
        let Some(pending) = self.pending.as_mut().filter(|_| serial == self.serial) else {
            return result.map(|_| false).map_err(|error| cli::reason(&error));
        };
        match focus_projection(result) {
            Ok(projection) => {
                pending.projection = Some(projection);
                Ok(true)
            }
            Err(why) => {
                self.cancel();
                Err(why)
            }
        }
    }

    fn advance(&mut self, live: &LiveFlow<'_>, reply: Option<FocusReply>) -> Result<Option<PanelKind>, String> {
        if let Some(answer) = reply
            && !self.receive(answer)?
        {
            return Ok(None);
        }
        let Some(pending) = self.pending.take() else { return Ok(None) };
        if pending.choice != live.choice {
            return Ok(None);
        }
        let panel = pending.ready(live).map_err(|why| {
            self.awaiting.remove(&self.serial);
            why.to_string()
        })?;
        if panel.is_none() {
            self.pending = Some(pending);
        }
        Ok(panel)
    }
}

enum Dispatch {
    Focus(u64, Vec<String>),
    Reopen(Busy, Vec<String>),
}

impl Recovery {
    fn capture(session: &Session, pane: u64, team: &Team) -> Option<Self> {
        let PaneKey::Here(workspace) = team.workspace else { return None };
        let (_, ws) = session.workspace(workspace)?;
        let role = team.exited_role.clone()?;
        let exits = ws.exited_roles().iter().cloned().collect();
        Some(Self { boot: session.boot.clone(), workspace, pane, ticket: team.lifetime(), role, exits, reopen: None })
    }

    fn reopen_choice(&self, session: &Session) -> Option<(Self, Reopen)> {
        let (_, ws) = session.workspace(self.workspace)?;
        let reopen = ws.reopen()?;
        Some((Self { reopen: Some(reopen), ..self.clone() }, reopen))
    }

    fn validate<'a>(&self, live: &LiveFlow<'a>) -> Result<&'a Workspace, &'static str> {
        let session = live.session.ok_or(FLOW_GONE)?;
        let current = live.flows.get(&PaneKey::Here(self.pane)).ok_or(FLOW_CHANGED)?;
        let (_, ws) = session.workspace(self.workspace).ok_or(FLOW_CHANGED)?;
        if self.boot.trim().is_empty() || session.boot != self.boot || current.lifetime() != self.ticket {
            return Err(FLOW_CHANGED);
        }
        if !current.is_lead(ws, self.pane) || !self.matches_exits(ws) {
            return Err(FLOW_CHANGED);
        }
        Ok(ws)
    }

    fn matches_exits(&self, ws: &Workspace) -> bool {
        let roles = ws.exited_roles();
        if let Some(expected) = self.reopen {
            return ws.reopen() == Some(expected) && self.exits == roles.iter().cloned().collect();
        }
        roles.contains(&self.role)
    }

    fn plan(&self, live: &LiveFlow<'_>) -> Result<Dispatch, String> {
        let ws = self.validate(live)?;
        if !ACTS_BOOT_SINCE.reached_by(live.release) {
            return Err(recovery_requirement(live.release));
        }
        let guard = |args| cli::with_boot(args, &self.boot);
        if self.reopen.is_some() {
            let (busy, command) = store::reopening(ws.id, &ws.name);
            return Ok(Dispatch::Reopen(busy, guard(command)));
        }
        let view = live.view.ok_or(FLOW_GONE)?;
        if live.session.and_then(|s| s.view.as_ref()).is_none_or(|v| v.id != view) {
            return Err(FLOW_GONE.into());
        }
        let command = cmd(&["focus", "--workspace", &ws.id.to_string(), "--json"]);
        Ok(Dispatch::Focus(view, guard(command)))
    }

    fn entry(self, label: impl Into<SharedString>, release: Option<Version>) -> Entry {
        if !ACTS_BOOT_SINCE.reached_by(release) {
            return resting(label);
        }
        item(label, move |this, _, cx| this.recover_flow(&self, cx))
    }
}

fn flow_actions(session: &Session, pane: u64, team: &Team, release: Option<Version>) -> Vec<Entry> {
    let PaneKey::Here(id) = team.workspace else { return Vec::new() };
    let mut entries = Vec::new();
    if let Some(action) = Recovery::capture(session, pane, team) {
        if !ACTS_BOOT_SINCE.reached_by(release) {
            entries.push(crate::context_menu::note(recovery_requirement(release)));
        }
        let reopen = action.reopen_choice(session);
        entries.push(action.entry("View flow", release));
        if let Some((recovery, what)) = reopen {
            entries.push(recovery.entry(what.label(), release));
        }
    }
    entries.extend(team.consent.iter().filter_map(|&pane| show_request(session, id, pane)));
    entries
}

fn pane_actions(session: &Session, flows: &AgentFlows, pane: u64, accounts: impl FnOnce() -> Vec<Entry>) -> Vec<Entry> {
    let Some(info) = session.pane(pane) else { return Vec::new() };
    let key = PaneKey::Here(pane);
    let fold = (session.agent_children(pane, flows) > 0).then(|| flows.action_fold(&key, info.collapsed));
    let p = pane.to_string();
    let mut entries = vec![act("Show", cmd(&["focus", "--pane", &p]))];
    if info.agent.is_some() {
        let marked = info.pending();
        let command = if marked { cmd(&["mark", "--pane", &p, "--reviewed"]) } else { cmd(&["mark", "--pane", &p]) };
        entries.push(act(mark_label(marked), command));
    }
    if let Some(collapsed) = fold {
        entries.push(fold_item(Fold::Pane(pane), collapsed));
    }
    if info.agent.is_none() {
        return entries;
    }
    entries.extend(accounts());
    entries.extend(context_item(info));
    entries.push(Entry::Separator);
    entries.push(danger("Close agent…", move |_, window, cx| forms::close_agent(pane, window, cx)));
    entries
}

impl Root {
    fn flow_state(&mut self, cx: &App) -> (LiveFlow<'_>, &mut FlowFocus) {
        let state = self.store.read(cx);
        let session = self.session.as_ref().filter(|_| self.conn == Conn::Connected);
        let view = state.view_id.filter(|id| self.own.view_id == Some(*id));
        let live = LiveFlow {
            session,
            flows: &self.side.flows,
            release: state.cli_release(),
            view,
            choice: state.choices.current(),
            local: state.shows_local(),
        };
        (live, &mut self.side.flow_focus)
    }

    fn recover_flow(&mut self, action: &Recovery, cx: &mut Context<Self>) {
        match action.plan(&self.flow_state(cx).0) {
            Err(why) => self.say(&why, cx),
            Ok(Dispatch::Reopen(busy, args)) => self.store.update(cx, |s, cx| s.run_aside_once(busy, args, cx)),
            Ok(Dispatch::Focus(view, args)) => self.focus_flow(action, view, args, cx),
        }
    }

    fn focus_flow(&mut self, action: &Recovery, view: u64, args: Vec<String>, cx: &mut Context<Self>) {
        let scoped = self.store.read(cx).with_view(args);
        let root = cx.weak_entity();
        let choices = self.store.read(cx).choices.clone();
        self.side.flow_focus.enqueue(action, view, &choices, |serial| {
            store::queued(cx, scoped, move |reply, cx| {
                let _ = root.update(cx, |this, cx| this.check_flow_focus(Some((serial, reply)), cx));
            });
        });
    }

    pub(crate) fn check_flow_focus(&mut self, reply: Option<FocusReply>, cx: &mut Context<Self>) {
        let (live, focus) = self.flow_state(cx);
        match focus.advance(&live, reply) {
            Ok(Some(panel)) => self.store.update(cx, |s, cx| s.open(panel, cx)),
            Ok(None) => {}
            Err(why) => self.say(&why, cx),
        }
    }

    pub(crate) fn open_target_menu(
        &mut self,
        target: Target,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut entries = self.menu_for(target, cx);
        if let Some(spot) = spot_of(target) {
            entries.extend(self.plugin_entries(spot, cx));
        }
        self.open_menu(at, entries, window, cx);
    }

    pub(crate) fn plugin_entries(&self, spot: Spot, cx: &App) -> Vec<Entry> {
        plugin_items(self.store.read(cx).plugins.offered(spot))
    }

    pub(super) fn open_new_menu(
        &mut self,
        project: Option<u64>,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_menu(at, vec![new_workspace_item(project), start_flow_item(project)], window, cx);
    }

    pub(super) fn open_agent_menu(
        &mut self,
        (pane, scope): (u64, &'static str),
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = PaneKey::Here(pane);
        let mut entries = Vec::new();
        if let (Some(session), Some(team)) = (self.session.as_ref(), self.side.flows.get(&key)) {
            entries.extend(flow_actions(session, pane, team, self.store.read(cx).cli_release()));
        }
        if !self.side.flows.loading(&key) {
            entries.extend(self.agent_menu(pane, cx));
            entries.extend(self.agent_entries(key, scope));
        }
        self.open_menu(at, entries, window, cx);
    }

    fn menu_for(&self, target: Target, cx: &App) -> Vec<Entry> {
        let Some(session) = self.session.as_ref() else { return Vec::new() };
        let openers = self.store.read(cx).openers.clone();
        match target {
            Target::Group(id) => group_menu(session, id),
            Target::Project(id) => project_menu(session, id, &openers),
            Target::Workspace(id) => workspace_menu(session, id, &openers, &self.side.look.current),
            Target::Tab(id) => self.tab_menu(id, cx),
        }
    }

    pub(crate) fn agent_menu(&self, pane: u64, cx: &App) -> Vec<Entry> {
        let Some(session) = self.session.as_ref() else { return Vec::new() };
        pane_actions(session, &self.side.flows, pane, || self.switch_account_item(pane, cx).into_iter().collect())
    }
}

#[cfg(test)]
mod tests;
