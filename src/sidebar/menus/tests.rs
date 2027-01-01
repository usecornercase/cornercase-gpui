use super::{
    ACTS_BOOT_SINCE, Dispatch, FlowFocus, LiveFlow, PanelKind, Recovery, Version, context_item, folder_items,
    group_menu, open_in_item, plugin_items, projects_menu, projects_tip, setup_args, spot_of, workspace_menu,
};
use crate::context_menu::{Entry, read_entries};
use crate::model::agent_flows::AgentFlows;
use crate::model::bots::Making;
use crate::model::{PaneInfo, PaneKey, Reopen, Session};
use crate::panels::files::open::{Found, Launch, Opener};
use crate::panels::plugins::{Offers, Spot, listed_offers};
use crate::sidebar::look::parse;
use crate::sidebar::{Fold, Target};
use crate::store::Choices;

const PROJECT: &str = r#"{"groups":[{"id":7,"name":"team"}],"projects":[{"id":1,"name":"shop","path":"/home/ana/code/shop","workspaces":[
    {"id":2,"name":"plain","path":"/home/ana/notes"},
    {"id":3,"name":"main","path":"/home/ana/code/shop","branch":"main"},
    {"id":4,"name":"dark","path":"/home/ana/code/dark","branch":"dark","worktree":true,
        "pull_request":{"number":485,"url":"https://x/485","state":"open"}},
    {"id":5,"name":"fresh","path":"/home/ana/code/fresh","branch":"fresh","worktree":true,"setup":"running"},
    {"id":6,"name":"broken","path":"/home/ana/code/broken","branch":"broken","worktree":true,"setup":"failed"},
    {"id":7,"name":"kept","path":"/home/ana/code/kept","branch":"kept","worktree":true,"closed_agents":2,"run":{"exited":["coder"]}},
    {"id":8,"name":"live","path":"/home/ana/code/live","branch":"live","worktree":true,"run":{"exited":["coder","reviewer"]}}]}]}"#;

const IMPORT: &str = "Import VS Code workspace…";

fn session() -> Session {
    serde_json::from_str(PROJECT).expect("a view line")
}

fn chosen(entries: &[Entry]) -> Vec<String> {
    entries
        .iter()
        .filter_map(|entry| match entry {
            Entry::Item { label, .. } | Entry::Submenu { label, .. } => Some(label.to_string()),
            Entry::Heading(_) | Entry::Resting { .. } | Entry::Note(_) | Entry::Separator => None,
        })
        .collect()
}

fn labels_with(workspace: u64, setup_of: &str) -> Vec<String> {
    let config = format!(r#"{{"projects":[{{"folder":"{setup_of}","setup":"npm ci"}}]}}"#);
    let look = parse(&config).expect("a config");
    chosen(&workspace_menu(&session(), workspace, &[], &look))
}

fn labels(workspace: u64) -> Vec<String> {
    labels_with(workspace, "/home/ana/code/shop")
}

fn offers_setup(labels: &[String]) -> bool {
    labels.iter().any(|label| label == "Run setup")
}

fn offers_the_check(labels: &[String]) -> bool {
    labels.iter().any(|label| label == "Merge check…")
}

#[test]
fn a_workspace_on_a_branch_offers_the_merge_check_with_nothing_shared() {
    assert!(offers_the_check(&labels(3)));
}

#[test]
fn a_plain_folder_offers_no_merge_check() {
    assert!(!offers_the_check(&labels(2)));
}

#[test]
fn the_merge_check_comes_after_the_pull_request() {
    let labels = labels(4);
    let check = labels.iter().position(|label| label == "Merge check…").expect("the entry");
    assert!(labels[check - 1].starts_with("Pull request #485"), "{labels:?}");
}

#[test]
fn a_worktree_of_a_project_with_a_setup_offers_to_run_it_again() {
    assert!(offers_setup(&labels(4)));
}

#[test]
fn a_worktree_whose_setup_failed_offers_to_retry_it() {
    assert!(offers_setup(&labels(6)));
}

#[test]
fn run_setup_sits_after_ports_as_in_the_rest_of_the_workspaces_menu() {
    let labels = labels(4);
    let setup = labels.iter().position(|label| label == "Run setup").expect("the entry");
    assert_eq!(labels[setup - 1], "Ports…");
}

#[test]
fn a_worktree_still_running_its_setup_offers_no_second_run() {
    assert!(!offers_setup(&labels(5)));
}

#[test]
fn a_workspace_without_a_worktree_has_no_setup_to_run() {
    assert!(!offers_setup(&labels(3)));
}

#[test]
fn a_worktree_of_a_project_without_a_setup_has_none_to_run() {
    assert!(!offers_setup(&labels_with(4, "/home/ana/code/other")));
}

#[test]
fn running_a_setup_shows_its_tab_and_names_the_workspace() {
    assert_eq!(setup_args(4), ["setup", "--workspace", "4", "--json", "--focus"]);
}

#[test]
fn the_projects_menu_offers_importing_a_vs_code_workspace() {
    assert_eq!(chosen(&projects_menu(None)), ["Open project…", "New group…", IMPORT]);
}

#[test]
fn the_projects_menu_offers_a_new_bot_after_a_new_group() {
    let labels = chosen(&projects_menu(Some(&Making::Offered)));
    assert_eq!(labels, ["Open project…", "New group…", "New bot…", IMPORT]);
}

#[test]
fn an_older_cornercase_here_rests_new_bot_and_says_why() {
    let here = Making::Here("Making a bot needs cornercase 0.13.77 or newer on this Mac (it has 0.13.73).".into());
    let entries = projects_menu(Some(&here));
    let rested: Vec<String> =
        read_entries(&entries).into_iter().filter(|(kind, _)| *kind == "resting").map(|(_, l)| l).collect();
    assert_eq!(rested, ["Making a bot needs cornercase 0.13.77 or newer on this Mac (it has 0.13.73).", "New bot…"]);
    assert_eq!(chosen(&entries), ["Open project…", "New group…", IMPORT]);
}

#[test]
fn an_older_server_leaves_new_bot_out_of_the_projects_menu() {
    let server = Making::Server("Making a bot needs cornercase 0.13.77 or newer: the server runs 0.13.73.".into());
    assert_eq!(chosen(&projects_menu(Some(&server))), ["Open project…", "New group…", IMPORT]);
}

#[test]
fn the_projects_tooltip_names_bots_only_when_one_can_be_made() {
    assert_eq!(projects_tip(Some(&Making::Offered)), "Open a project, add a group or make a bot");
    assert_eq!(projects_tip(Some(&Making::Server(String::new()))), "Open a project or add a group");
    assert_eq!(projects_tip(None), "Open a project or add a group");
}

#[test]
fn a_groups_menu_offers_importing_a_vs_code_workspace_after_adding_a_project() {
    let labels = chosen(&group_menu(&session(), 7));
    assert_eq!(labels[..2], ["Add project…", IMPORT]);
}

#[test]
fn a_pane_running_an_agent_offers_its_context() {
    let pane = PaneInfo { id: 1, agent: Some("claude".into()), ..PaneInfo::default() };
    assert!(context_item(&pane).is_some());
}

#[test]
fn a_pane_whose_agent_left_offers_no_context() {
    assert!(context_item(&PaneInfo::default()).is_none());
}

fn plugin_row(entry: &Entry) -> String {
    match entry {
        Entry::Item { label, .. } | Entry::Submenu { label, .. } => label.to_string(),
        Entry::Heading(name) => format!("[{name}]"),
        Entry::Resting { label } => format!("({label})"),
        Entry::Note(text) => text.to_string(),
        Entry::Separator => "---".to_string(),
    }
}

#[test]
fn a_plugins_actions_come_below_a_line_under_its_name() {
    let entries = plugin_items(listed_offers().offered(Spot::Workspace(3)));
    let rows: Vec<String> = entries.iter().map(plugin_row).collect();
    assert_eq!(rows, ["---", "[Notes]", "Say where", "Fail on purpose", "---", "[Deploy]", "Deploy now"]);
}

#[test]
fn with_no_plugin_a_menu_gets_nothing() {
    assert!(plugin_items(Offers::default().offered(Spot::Pane(1))).is_empty());
}

#[test]
fn each_row_offers_the_actions_of_its_own_kind() {
    assert_eq!(spot_of(Target::Project(1)), Some(Spot::Project(1)));
    assert_eq!(spot_of(Target::Workspace(2)), Some(Spot::Workspace(2)));
    assert_eq!(spot_of(Target::Tab(3)), Some(Spot::Tab(3)));
}

#[test]
fn a_group_offers_no_actions() {
    assert_eq!(spot_of(Target::Group(1)), None);
}

fn opener_labels(openers: &[Found]) -> Option<(String, Vec<String>)> {
    let label = |entry: &Entry| match entry {
        Entry::Item { label, .. } | Entry::Submenu { label, .. } => label.to_string(),
        Entry::Heading(_) | Entry::Resting { .. } | Entry::Note(_) | Entry::Separator => String::new(),
    };
    open_in_item("/work/shop", openers).map(|entry| match &entry {
        Entry::Submenu { entries, .. } => (label(&entry), entries.iter().map(label).collect()),
        other => (label(other), Vec::new()),
    })
}

#[test]
fn a_folder_nothing_can_open_has_no_open_in() {
    assert_eq!(opener_labels(&[(Opener::DefaultApp, Launch::Desktop)]), None);
}

#[test]
fn one_app_is_an_entry_of_its_own() {
    let only = [(Opener::VsCode, Launch::Command("/bin/code".into()))];
    assert_eq!(opener_labels(&only), Some(("Open in VS Code".to_string(), Vec::new())));
}

#[test]
fn several_apps_share_a_submenu_without_the_default_app() {
    let found = [
        (Opener::VsCode, Launch::Command("/bin/code".into())),
        (Opener::Zed, Launch::Command("/bin/zed".into())),
        (Opener::DefaultApp, Launch::Desktop),
    ];
    let names = vec!["Open in VS Code".to_string(), "Open in Zed".to_string()];
    assert_eq!(opener_labels(&found), Some(("Open in…".to_string(), names)));
}

#[test]
fn a_workspace_menu_reopens_its_closed_agents_first() {
    let labels = labels(7);
    assert!(labels.iter().any(|l| l == "Reopen 2 closed agents"));
    assert!(labels.iter().any(|l| l == "Forget 2 closed agents…"));
    assert!(!labels.iter().any(|l| l.contains("exited")));
}

#[test]
fn a_workspace_menu_reopens_its_runs_exited_agents_with_none_kept() {
    let labels = labels(8);
    assert!(labels.iter().any(|l| l == "Reopen 2 exited agents"));
    assert!(!labels.iter().any(|l| l.starts_with("Forget")));
}

#[test]
fn a_workspace_with_nothing_to_reopen_has_no_reopen_item() {
    for workspace in [2, 3, 4] {
        assert!(!labels(workspace).iter().any(|l| l.starts_with("Reopen")), "{workspace}");
    }
}

#[test]
fn a_folder_is_opened_here_and_only_copied_through_remote() {
    let only = [(Opener::VsCode, Launch::Command("/bin/code".into()))];
    let kinds = |here| read_entries(&folder_items("/work/shop", &only, here));
    let want = |rows: &[(&'static str, &str)]| rows.iter().map(|(k, l)| (*k, l.to_string())).collect::<Vec<_>>();
    assert_eq!(kinds(true), want(&[("item", "Open in VS Code"), ("item", "Copy path")]));
    assert_eq!(kinds(false), want(&[("item", "Copy path")]));
}

fn startup(revision: usize) -> Session {
    let line = crate::test_util::fixture!("flows/startup.jsonl").lines().nth(revision - 1).expect("revision");
    serde_json::from_str(line).expect("view")
}

#[test]
fn the_terminal_keeps_the_live_agent_actions_before_any_loading_paint() {
    let mut flows = AgentFlows::default();
    flows.reconcile(&startup(1));
    let mut live = startup(10);
    live.collapsed_sections.agents = true;
    let mut look = super::Look::default();
    look.follow_visibility(&crate::prefs::Prefs { show_projects: false, show_workspaces: false, ..Default::default() });
    assert_eq!(look.layout(), crate::sidebar::Arrangement::AgentsOnly);
    assert!(look.agents());
    assert!(live.collapsed_sections.folded(crate::model::Section::Agents));
    flows.reconcile(&live);
    let key = PaneKey::Here(8);
    assert!(flows.loading(&key));
    assert!(!flows.menu_available(&key));
    let pane = live.pane(8).expect("live");
    let entries = super::pane_actions(&live, &flows, 8, || vec![crate::context_menu::item("Switch", |_, _, _| {})]);
    let actions = chosen(&entries);
    assert_eq!(actions[0], "Show");
    assert_eq!(
        &actions[1..],
        [super::mark_label(pane.pending()), "Expand", "Switch", crate::dialogs::VIEW_CONTEXT, "Close agent…"]
    );
}

#[test]
fn both_idle_requests_have_show_entries_before_either_role_reports_progress() {
    let mut flows = AgentFlows::default();
    let mut view = startup(3);
    view.version = "0.13.71".into();
    for tab in &mut view.projects[0].workspaces[1].tabs[1..3] {
        tab.panes[0].status = Some("idle".into());
    }
    flows.reconcile(&view);
    let lead = PaneKey::Here(8);
    assert!(!flows.menu_available(&lead));
    flows.consent(&view, 6, &[9]);
    flows.consent(&view, 6, &[10]);
    assert!(flows.menu_available(&lead));
    let team = flows.get(&lead).expect("loading");
    assert_eq!(chosen(&super::flow_actions(&view, 8, team, Some(ACTS_BOOT_SINCE))), ["Show role1", "Show role2"]);
    assert_eq!(team.consent, [9, 10]);
    for &id in &team.consent {
        assert_eq!(view.pane(id).expect("idle member").status.as_deref(), Some("idle"));
    }
}

#[test]
fn a_member_back_at_the_shell_leaves_recovery_on_the_expanded_lead_in_agents_alone() {
    let mut view = startup(3);
    view.version = "0.13.71".into();
    let ws = &mut view.projects[0].workspaces[1];
    let shell = &mut ws.tabs[2].panes[0];
    shell.agent = None;
    shell.status = None;
    ws.run.as_mut().expect("run").exited.push("role2".into());
    ws.tabs[0].panes[0].collapsed = false;
    let mut flows = AgentFlows::default();
    flows.reconcile(&view);
    let key = PaneKey::Here(8);
    assert!(flows.expand(&key));
    let visible = view.section_agents(&view.project_order(), |_| false, &flows);
    assert!(!visible.iter().any(|row| PaneKey::from(row) == PaneKey::Here(10)));
    assert_eq!(flows.details(&key, "shell".into()), "Flow needs attention · role2 exited · shell");
    assert_eq!(flows.target(&key, 6), None);
    let entries = super::flow_actions(&view, 8, flows.get(&key).expect("lead"), Some(ACTS_BOOT_SINCE));
    assert_eq!(chosen(&entries), ["View flow", "Reopen 1 exited agent"]);
}

#[test]
fn the_retained_shell_menu_loses_its_recovery_entries_when_the_role_has_recovered() {
    let mut view = startup(3);
    let mut flows = AgentFlows::default();
    view.projects[0].workspaces[1].run.as_mut().expect("run").exited.push("role2".into());
    flows.reconcile(&view);
    let saved = retained(&view, &flows);
    view.projects[0].workspaces[1].run.as_mut().expect("run").exited.clear();
    view.projects[0].workspaces[1].closed_agents = Some(2);
    flows.reconcile(&view);
    assert!(saved.plan(&live(&view, &flows)).is_err());
}

fn live<'a>(session: &'a Session, flows: &'a AgentFlows) -> LiveFlow<'a> {
    LiveFlow { session: Some(session), flows, release: Some(ACTS_BOOT_SINCE), view: Some(31), choice: 0, local: true }
}

fn retained(session: &Session, flows: &AgentFlows) -> Recovery {
    let team = flows.get(&PaneKey::Here(8)).expect("shell");
    Recovery::capture(session, 8, team).expect("retained action")
}

fn broken() -> (Session, AgentFlows, Recovery) {
    let mut session = startup(3);
    session.view = Some(crate::model::ViewInfo {
        id: 31,
        projection: 7,
        shown: crate::model::Shown { workspace: Some(6), ..Default::default() },
        ..Default::default()
    });
    let other = &mut session.projects[0].workspaces[0];
    other.run = Some(crate::model::WorkspaceRun::default());
    other.tabs[0].panes[0].role = Some("orchestrator".into());
    let ws = &mut session.projects[0].workspaces[1];
    let shell = &mut ws.tabs[2].panes[0];
    shell.agent = None;
    shell.status = None;
    ws.run.as_mut().expect("run").exited.push("role2".into());
    let mut flows = AgentFlows::default();
    flows.reconcile(&session);
    let action = retained(&session, &flows);
    (session, flows, action)
}

#[test]
fn a_current_flow_uses_the_same_boot_for_focus_and_for_the_workspaces_one_reopen_job() {
    let (mut view, mut flows, action) = broken();
    let (reopen, label) = action.reopen_choice(&view).expect("exit");
    assert_eq!(label, Reopen::Exited(1));
    view.revision += 1;
    view.projects[0].workspaces[1].name = "renamed".into();
    flows.reconcile(&view);
    let shown = live(&view, &flows);
    let Dispatch::Focus(id, args) = action.plan(&shown).expect("focus") else { panic!("focus") };
    assert_eq!(id, 31);
    assert_eq!(args, ["focus", "--workspace", "6", "--json", "--boot", "local"]);
    assert_eq!(answer(&action, &shown), Ok(Some(PanelKind::Flow)));
    let Dispatch::Reopen(busy, command) = reopen.plan(&shown).expect("role") else { panic!("reopen") };
    assert_eq!(busy.key(), crate::store::reopen_key(6));
    assert_eq!(busy, crate::store::reopening(6, "renamed").0);
    assert_eq!(command, ["agents", "reopen", "--workspace", "6", "--boot", "local"]);
}

fn refuses_both(action: &Recovery, live: &LiveFlow<'_>) {
    assert!(action.plan(live).is_err());
    let mut reopen = action.clone();
    reopen.reopen = Some(Reopen::Exited(1));
    assert!(reopen.plan(live).is_err());
    assert!(answer(action, live).is_err());
}

#[test]
fn disconnects_boot_reuse_and_reappearing_teams_in_the_same_boot_invalidate_both_actions() {
    let (view, mut flows, saved) = broken();
    refuses_both(&saved, &LiveFlow { session: None, ..live(&view, &flows) });
    flows.reconcile(&startup(1));
    flows.reconcile(&view);
    refuses_both(&saved, &live(&view, &flows));
    let fresh = retained(&view, &flows);
    let mut restarted = view.clone();
    restarted.boot = "another".into();
    flows.reconcile(&restarted);
    refuses_both(&fresh, &live(&restarted, &flows));
    let blank = Recovery { boot: String::new(), ..fresh };
    restarted.boot.clear();
    flows.reconcile(&restarted);
    refuses_both(&blank, &live(&restarted, &flows));
}

#[test]
fn the_current_workspace_must_still_hold_the_same_single_lead_and_a_run() {
    let (view, mut flows, saved) = broken();
    for change in ["remove", "replace", "duplicate", "no run", "gone"] {
        let mut next = view.clone();
        let ws = &mut next.projects[0].workspaces[1];
        match change {
            "remove" => ws.tabs[0].panes[0].role = None,
            "replace" => ws.tabs[0].panes[0].id = 91,
            "duplicate" => ws.tabs[1].panes[0].role.clone_from(&view.pane(8).expect("lead").role),
            "no run" => ws.run = None,
            _ => ws.id = 44,
        }
        let prior = retained(&view, &flows);
        flows.reconcile(&next);
        refuses_both(&prior, &live(&next, &flows));
        flows.reconcile(&view);
    }
    assert!(saved.plan(&live(&view, &flows)).is_err());
}

#[test]
fn a_retained_reopen_checks_the_role_set_and_the_exact_closed_first_choice() {
    let (mut view, mut flows, saved) = broken();
    let (original, _) = saved.reopen_choice(&view).expect("exit");
    view.projects[0].workspaces[1].run.as_mut().expect("run").exited = vec!["role3".into()];
    flows.reconcile(&view);
    assert!(original.plan(&live(&view, &flows)).is_err());
    let ws = &mut view.projects[0].workspaces[1];
    ws.run.as_mut().expect("run").exited = vec!["role2".into()];
    ws.closed_agents = Some(1);
    flows.reconcile(&view);
    assert!(original.plan(&live(&view, &flows)).is_err());
    let (closed, _) = retained(&view, &flows).reopen_choice(&view).expect("closed first");
    assert_eq!(closed.reopen, Some(Reopen::Closed(1)));
    assert!(matches!(closed.plan(&live(&view, &flows)), Ok(Dispatch::Reopen(..))));
    view.projects[0].workspaces[1].closed_agents = Some(2);
    flows.reconcile(&view);
    assert!(closed.plan(&live(&view, &flows)).is_err());
}

#[test]
fn a_focus_refusal_a_missing_view_or_a_new_view_never_opens_the_panel() {
    let (session, flows, saved) = broken();
    let mut live = live(&session, &flows);
    let (mut focus, id) = sent(&saved);
    let refused = Err(anyhow::anyhow!("wrong boot"));
    assert_eq!(focus.advance(&live, Some((id, refused))), Err("wrong boot".into()));
    assert_eq!(focus.advance(&live, None), Ok(None));
    live.view = None;
    assert!(saved.plan(&live).is_err());
    assert!(answer(&saved, &live).is_err());
    live.view = Some(32);
    assert!(answer(&saved, &live).is_err());
    assert!(saved.plan(&live).is_err());
    let mut next = session.clone();
    next.view.as_mut().expect("view").id = 32;
    live.session = Some(&next);
    assert!(matches!(saved.plan(&live), Ok(Dispatch::Focus(32, _))));
}

#[test]
fn both_roles_must_still_be_exited_to_reopen_them_in_any_order() {
    let (mut session, mut flows, _) = broken();
    let ws = &mut session.projects[0].workspaces[1];
    ws.run.as_mut().expect("run").exited.push("role5".into());
    flows.reconcile(&session);
    let (action, _) = retained(&session, &flows).reopen_choice(&session).expect("both roles");
    session.projects[0].workspaces[1].run.as_mut().expect("run").exited.reverse();
    flows.reconcile(&session);
    assert!(matches!(action.plan(&live(&session, &flows)), Ok(Dispatch::Reopen(..))));
    session.projects[0].workspaces[1].run.as_mut().expect("run").exited[0] = "role4".into();
    flows.reconcile(&session);
    assert!(action.plan(&live(&session, &flows)).is_err());
}

fn resting_recovery(entries: &[Entry], old: Option<Version>) -> String {
    let [Entry::Note(note), Entry::Resting { label: focus }, Entry::Resting { label: again }] = entries else {
        panic!("both actions rest")
    };
    assert_eq!(focus.as_ref(), "View flow");
    assert_eq!(again.as_ref(), "Reopen 1 exited agent");
    let parser = crate::cli::newer_here(ACTS_BOOT_SINCE, old, crate::platform::Os::CURRENT);
    let expected = format!("Flow recovery needs {parser}");
    assert_eq!(note.as_ref(), expected);
    assert!(note.contains(crate::desktop::machine(crate::platform::Os::CURRENT)));
    assert_eq!(note.contains("0.13.62"), old.is_some());
    expected
}

#[test]
fn recovery_needs_a_known_parser_for_boot_guards_at_menu_time_and_again_when_chosen() {
    let (session, flows, action) = broken();
    let mut live = live(&session, &flows);
    let team = flows.get(&PaneKey::Here(8)).expect("shell");
    let (reopen, _) = action.reopen_choice(&session).expect("reopen");
    for old in [None, Some(Version::new(0, 13, 62))] {
        let entries = super::flow_actions(&session, 8, team, old);
        assert_eq!(chosen(&entries), Vec::<String>::new());
        let expected = resting_recovery(&entries, old);
        live.release = old;
        for retained in [&action, &reopen] {
            assert_eq!(retained.plan(&live).err(), Some(expected.clone()));
        }
    }
    live.release = Some(Version::new(0, 13, 63));
    let entries = super::flow_actions(&session, 8, team, live.release);
    assert_eq!(chosen(&entries), ["View flow", "Reopen 1 exited agent"]);
    assert!(matches!(action.plan(&live), Ok(Dispatch::Focus(..))));
    assert!(matches!(reopen.plan(&live), Ok(Dispatch::Reopen(..))));
}

#[test]
fn the_terminal_menu_tracks_the_explicit_choice_while_the_agents_header_stays_folded() {
    check_terminal_choice(true);
    check_terminal_choice(false);
}

fn check_terminal_choice(collapsed: bool) {
    let mut side = crate::sidebar::SideState::default();
    side.flows.reconcile(&startup(1));
    let mut session = startup(10);
    session.collapsed_sections.agents = true;
    session.projects[0].workspaces[1].tabs[0].panes[0].collapsed = collapsed;
    side.flows.reconcile(&session);
    let menu = |s: &Session, f: &AgentFlows| chosen(&super::pane_actions(s, f, 8, Vec::new));
    assert_eq!(menu(&session, &side.flows)[2], "Expand");
    let answer = side.fold_request(Fold::Pane(8), false, Some(&mut session));
    assert_eq!(answer.is_some(), collapsed);
    assert_eq!(menu(&session, &side.flows)[2], "Collapse");
    assert_eq!(session.projects[0].workspaces[1].sidebar_rows(&side.flows).len(), 1);
    assert!(side.flows.loading(&PaneKey::Here(8)));
    let again = side.fold_request(Fold::Pane(8), true, Some(&mut session));
    assert_eq!(again, Some(Fold::Pane(8).args(true)));
    assert_eq!(menu(&session, &side.flows)[2], "Expand");
    let ticket = side.flows.loading_ticket(&PaneKey::Here(8)).expect("still due");
    assert!(side.flows.after_paint(ticket));
    assert_eq!(session.projects[0].workspaces[1].sidebar_rows(&side.flows).len(), 1);
}

#[test]
fn a_live_leader_that_fails_on_arrival_offers_recovery_without_an_old_show_request() {
    let mut idle = startup(3);
    idle.projects[0].workspaces[1].tabs[1].panes[0].status = Some("idle".into());
    let mut flows = AgentFlows::default();
    flows.reconcile(&startup(1));
    flows.reconcile(&idle);
    flows.consent(&idle, 6, &[9]);
    let key = PaneKey::Here(8);
    let entries = |s: &Session, f: &AgentFlows| {
        chosen(&super::flow_actions(s, 8, f.get(&key).expect("team"), Some(ACTS_BOOT_SINCE)))
    };
    assert_eq!(entries(&idle, &flows), ["Show role1"]);
    let mut session = startup(10);
    session.projects[0].workspaces[1].tabs[1].panes[0].status = Some("idle".into());
    session.projects[0].workspaces[1].tabs[2].panes[0].status = Some("failed".into());
    for _ in 0..2 {
        flows.reconcile(&session);
        assert_eq!(entries(&session, &flows), Vec::<String>::new());
        assert_eq!(flows.status(&key, None), Some("failed"));
    }
}

#[test]
fn losing_the_original_exit_invalidates_a_retained_focus_even_if_a_second_exit_stays() {
    let (mut session, mut flows, _) = broken();
    session.projects[0].workspaces[1].run.as_mut().expect("run").exited.push("role3".into());
    flows.reconcile(&session);
    let action = retained(&session, &flows);
    session.projects[0].workspaces[1].run.as_mut().expect("run").exited.remove(0);
    flows.reconcile(&session);
    refuses_both(&action, &live(&session, &flows));
}

#[test]
fn a_reply_after_the_run_was_recovered_does_not_open_a_different_flows_panel() {
    let (mut session, mut flows, saved) = broken();
    assert!(matches!(saved.plan(&live(&session, &flows)), Ok(Dispatch::Focus(..))));
    session.projects[0].workspaces[1].run.as_mut().expect("run").exited.clear();
    flows.reconcile(&session);
    assert!(answer(&saved, &live(&session, &flows)).is_err());
}

fn sent_with(action: &Recovery, choices: &Choices) -> (FlowFocus, u64) {
    let mut focus = FlowFocus::default();
    let mut serial = 0;
    focus.enqueue(action, 31, choices, |id| serial = id);
    (focus, serial)
}

fn sent(action: &Recovery) -> (FlowFocus, u64) {
    sent_with(action, &Choices::default())
}

fn accepted(id: u64) -> super::FocusReply {
    (id, Ok(r#"{"tab":12,"projection":7}"#.into()))
}

fn answer(action: &Recovery, live: &LiveFlow<'_>) -> Result<Option<PanelKind>, String> {
    let (mut focus, serial) = sent(action);
    focus.advance(live, Some(accepted(serial)))
}

fn show(session: &mut Session, workspace: u64, projection: u64) {
    let view = session.view.as_mut().expect("view");
    view.shown.workspace = Some(workspace);
    view.projection = projection;
    assert!(session.shown_runs_flow());
}

#[test]
fn a_focus_reply_must_not_open_the_run_still_shown_in_the_same_view() {
    let (mut session, mut flows, saved) = broken();
    show(&mut session, 3, 6);
    flows.reconcile(&session);
    let (mut focus, id) = sent(&saved);
    assert_eq!(focus.advance(&live(&session, &flows), Some(accepted(id))), Ok(None));
    session.revision += 1;
    assert_eq!(focus.advance(&live(&session, &flows), None), Ok(None));
    show(&mut session, 6, 7);
    flows.reconcile(&session);
    let now = live(&session, &flows);
    assert_eq!(focus.advance(&now, None), Ok(Some(PanelKind::Flow)));
    assert_eq!(focus.advance(&now, None), Ok(None));
    assert_eq!(focus.advance(&now, Some(accepted(id))), Ok(None));
}

#[test]
fn a_matching_snapshot_can_arrive_before_the_reply_or_already_be_current() {
    let (mut session, flows, saved) = broken();
    for already_there in [false, true] {
        let (mut focus, id) = sent(&saved);
        if !already_there {
            show(&mut session, 3, 6);
            assert_eq!(focus.advance(&live(&session, &flows), None), Ok(None));
            show(&mut session, 6, 7);
            assert_eq!(focus.advance(&live(&session, &flows), None), Ok(None));
        }
        let current = live(&session, &flows);
        assert_eq!(focus.advance(&current, Some(accepted(id))), Ok(Some(PanelKind::Flow)));
        assert_eq!(focus.advance(&current, Some(accepted(id))), Ok(None));
        assert_eq!(focus.advance(&current, None), Ok(None));
    }
}

#[test]
fn only_a_local_view_can_open_the_dock_even_if_the_reply_beats_the_move_message() {
    let (session, flows, action) = broken();
    let (mut focus, id) = sent(&action);
    let mut live = live(&session, &flows);
    live.local = false;
    assert_eq!(focus.advance(&live, Some(accepted(id))), Ok(None));
    live.local = true;
    assert_eq!(focus.advance(&live, None), Ok(Some(PanelKind::Flow)));
    assert_eq!(focus.advance(&live, None), Ok(None));
}

#[test]
fn a_later_selection_in_the_same_view_wins_even_after_a_return_or_skipped_updates() {
    let (mut session, flows, action) = broken();
    for (workspace, projection) in [(3, 7), (3, 8), (6, 9)] {
        let (mut focus, id) = sent(&action);
        show(&mut session, workspace, projection);
        assert!(focus.advance(&live(&session, &flows), Some(accepted(id))).is_err());
        show(&mut session, 6, 7);
        assert_eq!(focus.advance(&live(&session, &flows), None), Ok(None));
    }
}

#[test]
fn a_later_command_cancels_the_opening_even_before_its_first_snapshot() {
    let (session, flows, action) = broken();
    let choices = Choices::default();
    let queue = choices.clone();
    let mut focus = FlowFocus::default();
    for another in [false, true] {
        let mut id = 0;
        focus.enqueue(&action, 31, &choices, |serial| {
            queue.moved();
            id = serial;
        });
        if another {
            queue.moved();
        }
        let current = LiveFlow { choice: choices.current(), ..live(&session, &flows) };
        let expected = (!another).then_some(PanelKind::Flow);
        assert_eq!(focus.advance(&current, Some(accepted(id))), Ok(expected));
        assert_eq!(focus.advance(&current, None), Ok(None));
    }
}

#[test]
fn setup_and_folder_jobs_keep_files_selected_before_the_workspace_line_arrives() {
    use crate::sidebar::opening::{import_args, open_args};

    let (session, flows, action) = broken();
    for command in [setup_args(3), open_args("/git/example", Some(4)), import_args("team.code-workspace", None)] {
        let choices = Choices::default();
        let mut dock = Some(PanelKind::Files);
        let (mut focus, serial) = sent_with(&action, &choices);
        let scoped = crate::store::scoped_to(Some(31), command);
        assert!(scoped.ends_with(&["--view".into(), "31".into()]));
        assert!(choices.dispatch_job(&scoped));
        let current = LiveFlow { choice: choices.current(), ..live(&session, &flows) };
        if let Some(panel) = focus.advance(&current, Some(accepted(serial))).expect("success") {
            choices.dock(&mut dock, Some(panel));
        }
        assert_eq!(dock, Some(PanelKind::Files));
        assert_eq!(focus.advance(&current, None), Ok(None));
    }
}

fn rejected(id: u64) -> super::FocusReply {
    let refusal = crate::cli::refused_boot("focus", Some(4), b"wrong boot").expect("status 4");
    (id, Err(refusal))
}

#[test]
fn a_new_tab_wins_but_the_boot_refusal_is_reported_once_in_either_message_order() {
    let (session, flows, action) = broken();
    for moved_first in [true, false] {
        let choices = Choices::default();
        let (mut focus, serial) = sent_with(&action, &choices);
        choices.moved();
        let current = LiveFlow { choice: choices.current(), ..live(&session, &flows) };
        if moved_first {
            assert_eq!(focus.advance(&current, None), Ok(None));
        }
        assert_eq!(focus.advance(&current, Some(rejected(serial))), Err("wrong boot".into()));
        assert_eq!(focus.advance(&current, Some(rejected(serial))), Ok(None));
        assert_eq!(focus.advance(&current, None), Ok(None));
        assert_eq!(focus.advance(&current, Some(accepted(serial))), Ok(None));
        assert_eq!(focus.advance(&current, None), Ok(None));
    }
}

#[test]
fn cancellation_before_a_refusal_cannot_steal_the_next_opening() {
    let (session, flows, action) = broken();
    let choices = Choices::default();
    let (mut focus, old) = sent_with(&action, &choices);
    let mut dock = None;
    choices.dock(&mut dock, Some(PanelKind::Files));
    let current = LiveFlow { choice: choices.current(), ..live(&session, &flows) };
    assert_eq!(focus.advance(&current, None), Ok(None));
    let mut next = 0;
    focus.enqueue(&action, 31, &choices, |id| next = id);
    assert_eq!(focus.advance(&current, Some(rejected(old))), Err("wrong boot".into()));
    assert_eq!(focus.advance(&current, Some(rejected(old))), Ok(None));
    assert_eq!(focus.advance(&current, None), Ok(None));
    assert_eq!(focus.advance(&current, Some(accepted(next))), Ok(Some(PanelKind::Flow)));
    assert_eq!(focus.advance(&current, None), Ok(None));
}

#[test]
fn a_reply_for_an_older_request_cannot_approve_or_clear_the_newer_one() {
    let (session, flows, action) = broken();
    let live = live(&session, &flows);
    for failure in [true, false] {
        let (mut focus, a) = sent(&action);
        let mut b = 0;
        focus.enqueue(&action, 31, &Choices::default(), |id| b = id);
        let late = if failure { Some((a, Err(anyhow::anyhow!("refused")))) } else { Some(accepted(a)) };
        let result = focus.advance(&live, late);
        assert_eq!(result, if failure { Err("refused".into()) } else { Ok(None) });
        assert_eq!(focus.advance(&live, None), Ok(None));
        assert_eq!(focus.advance(&live, Some(accepted(b))), Ok(Some(PanelKind::Flow)));
    }
}

#[test]
fn a_reconnect_cannot_reuse_a_pending_action_even_with_identical_numbers() {
    let (session, flows, action) = broken();
    let (mut focus, id) = sent(&action);
    focus.cancel();
    assert_eq!(focus.advance(&live(&session, &flows), Some(accepted(id))), Ok(None));
}

#[test]
fn an_invalid_focus_answer_is_reported_once_and_cannot_open_on_a_later_snapshot() {
    let (session, flows, action) = broken();
    let live = live(&session, &flows);
    for output in ["", "not json", "{}", r#"{"projection":"7"}"#, r#"{"projection":-1}"#] {
        let (mut focus, id) = sent(&action);
        assert!(focus.advance(&live, Some((id, Ok(output.into())))).is_err());
        assert_eq!(focus.advance(&live, Some(accepted(id))), Ok(None));
        assert_eq!(focus.advance(&live, None), Ok(None));
    }
}

#[test]
fn the_snapshot_view_must_still_exist_and_match_even_when_the_connection_keeps_its_id() {
    let (mut session, flows, action) = broken();
    session.view.as_mut().expect("view").id = 32;
    assert!(answer(&action, &live(&session, &flows)).is_err());
    session.view = None;
    assert!(answer(&action, &live(&session, &flows)).is_err());
}

#[test]
fn the_dock_choice_outlasts_a_delayed_success_even_when_the_user_returns_to_the_same_state() {
    let (session, flows, action) = broken();
    for path in [vec![], vec![Some(PanelKind::Files)], vec![None], vec![Some(PanelKind::Files), None]] {
        let mut dock = if path.first() == Some(&None) { Some(PanelKind::Files) } else { None };
        let choices = Choices::default();
        let (mut focus, id) = sent_with(&action, &choices);
        for &next in &path {
            choices.dock(&mut dock, next);
        }
        let current = LiveFlow { choice: choices.current(), ..live(&session, &flows) };
        if let Some(panel) = focus.advance(&current, Some(accepted(id))).expect("success") {
            choices.dock(&mut dock, Some(panel));
        }
        let expected = path.last().copied().unwrap_or(Some(PanelKind::Flow));
        assert_eq!(dock, expected);
        assert_eq!(focus.advance(&current, None), Ok(None));
    }
}

#[test]
fn changing_panels_while_the_stream_catches_up_preserves_the_last_panel() {
    let (mut session, flows, action) = broken();
    show(&mut session, 3, 6);
    let choices = Choices::default();
    let (mut focus, id) = sent_with(&action, &choices);
    assert_eq!(focus.advance(&live(&session, &flows), Some(accepted(id))), Ok(None));
    let mut dock = Some(PanelKind::Changes);
    choices.dock(&mut dock, Some(PanelKind::Files));
    show(&mut session, 6, 7);
    let live = LiveFlow { choice: choices.current(), ..live(&session, &flows) };
    assert_eq!(focus.advance(&live, None), Ok(None));
    assert_eq!(dock, Some(PanelKind::Files));
}

#[test]
fn returning_from_another_machine_or_chat_before_the_reply_still_keeps_the_users_selection() {
    use crate::model::bots::BotKey;
    use crate::model::place::{Moved, Showing};
    use crate::model::{MachinePlace, MachineSeen, ThereWorkspace};

    let (session, flows, action) = broken();
    let place = MachinePlace::at(&MachineSeen::default(), &ThereWorkspace::default(), None);
    for pick in [Moved::Machine(place), Moved::Bot(BotKey::here("help"))] {
        let choices = Choices::default();
        let (mut focus, id) = sent_with(&action, &choices);
        let other = choices.select(Showing::Local, pick);
        assert_eq!(choices.select(other, Moved::Local), Showing::Local);
        let current = LiveFlow { choice: choices.current(), ..live(&session, &flows) };
        assert_eq!(focus.advance(&current, Some(accepted(id))), Ok(None));
        assert_eq!(focus.advance(&current, None), Ok(None));
    }
}

#[test]
fn a_recovered_role_during_the_wait_for_the_view_ends_the_request_permanently() {
    let (mut session, mut flows, action) = broken();
    show(&mut session, 3, 6);
    let (mut focus, id) = sent(&action);
    assert_eq!(focus.advance(&live(&session, &flows), Some(accepted(id))), Ok(None));
    session.projects[0].workspaces[1].run.as_mut().expect("run").exited.clear();
    flows.reconcile(&session);
    assert!(focus.advance(&live(&session, &flows), None).is_err());
    let (restored, next, _) = broken();
    assert_eq!(focus.advance(&live(&restored, &next), None), Ok(None));
    assert_eq!(focus.advance(&live(&restored, &next), Some(accepted(id))), Ok(None));
}

#[test]
fn a_read_or_a_background_reopen_leaves_the_requested_panel_available() {
    let (session, flows, action) = broken();
    let choices = Choices::default();
    let (mut focus, id) = sent_with(&action, &choices);
    let read = super::cmd(&["status", "--json"]);
    let (_, reopen) = crate::store::reopening(3, "other");
    for job in [read, reopen] {
        assert!(!choices.dispatch_job(&job));
    }
    let now = LiveFlow { choice: choices.current(), ..live(&session, &flows) };
    assert_eq!(focus.advance(&now, Some(accepted(id))), Ok(Some(PanelKind::Flow)));
}

#[test]
fn a_later_job_cancels_the_wait_for_the_snapshot_even_after_a_successful_reply() {
    let (mut session, flows, action) = broken();
    let choices = Choices::default();
    let (mut focus, serial) = sent_with(&action, &choices);
    show(&mut session, 3, 6);
    assert_eq!(focus.advance(&live(&session, &flows), Some(accepted(serial))), Ok(None));
    let job = crate::store::scoped_to(Some(31), setup_args(3));
    assert!(choices.dispatch_job(&job));
    show(&mut session, 6, 7);
    let now = LiveFlow { choice: choices.current(), ..live(&session, &flows) };
    assert_eq!(focus.advance(&now, None), Ok(None));
    assert_eq!(focus.advance(&now, None), Ok(None));
}

#[test]
fn a_stale_team_toast_before_the_reply_is_the_only_error_for_that_request() {
    let (mut session, mut flows, action) = broken();
    let (mut focus, serial) = sent(&action);
    session.projects[0].workspaces[1].run.as_mut().expect("run").exited.clear();
    flows.reconcile(&session);
    let current = live(&session, &flows);
    assert_eq!(focus.advance(&current, None), Err(super::FLOW_CHANGED.into()));
    assert_eq!(focus.advance(&current, Some(rejected(serial))), Ok(None));
    assert_eq!(focus.advance(&current, None), Ok(None));
}

#[test]
fn a_late_refusal_after_a_dock_choice_reports_its_own_error_without_touching_files() {
    let (session, flows, action) = broken();
    let choices = Choices::default();
    let (mut focus, id) = sent_with(&action, &choices);
    let mut dock = None;
    choices.dock(&mut dock, Some(PanelKind::Files));
    let now = LiveFlow { choice: choices.current(), ..live(&session, &flows) };
    assert_eq!(focus.advance(&now, None), Ok(None));
    let failed = Err(anyhow::anyhow!("cornercase focus: Error: workspace vanished"));
    assert_eq!(focus.advance(&now, Some((id, failed))), Err("workspace vanished".into()));
    assert_eq!(focus.advance(&now, None), Ok(None));
    assert_eq!(dock, Some(PanelKind::Files));
}
