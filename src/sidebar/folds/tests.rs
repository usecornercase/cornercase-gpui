use super::*;
use crate::model::{Group, PaneInfo, Project, Section, Tab, Workspace};

fn session(collapsed: bool) -> Session {
    let pane = PaneInfo { id: 40, collapsed, ..Default::default() };
    let tab = Tab { id: 30, panes: vec![pane], ..Default::default() };
    let workspace = Workspace { id: 20, collapsed, tabs: vec![tab], ..Default::default() };
    Session {
        groups: vec![Group { id: 1, collapsed, ..Default::default() }],
        projects: vec![Project { id: 10, collapsed, workspaces: vec![workspace], ..Default::default() }],
        ..Default::default()
    }
}

fn project_folded(session: &Session) -> bool {
    session.projects[0].collapsed
}

#[test]
fn a_fold_shows_at_once_in_the_session() {
    let mut folds = Folds::default();
    let mut shown = session(false);
    for fold in [Fold::Group(1), Fold::Project(10), Fold::Workspace(20), Fold::Pane(40)] {
        folds.set(fold, true, Some(&mut shown));
    }
    let workspace = &shown.projects[0].workspaces[0];
    assert!(shown.groups[0].collapsed && project_folded(&shown) && workspace.collapsed);
    assert!(workspace.tabs[0].panes[0].collapsed);
}

#[test]
fn a_session_from_before_the_fold_does_not_undo_it() {
    let mut folds = Folds::default();
    folds.set(Fold::Project(10), true, None);
    let mut stale = session(false);
    folds.apply(&mut stale);
    assert!(project_folded(&stale));
}

#[test]
fn a_session_that_shows_the_fold_ends_it() {
    let mut folds = Folds::default();
    folds.set(Fold::Project(10), true, None);
    folds.apply(&mut session(true));
    let mut later = session(false);
    folds.apply(&mut later);
    assert!(!project_folded(&later));
}

#[test]
fn after_the_answer_the_next_session_has_the_last_word() {
    let mut folds = Folds::default();
    folds.set(Fold::Project(10), true, None);
    folds.answered(Fold::Project(10), true, true, None);
    let mut unfolded_elsewhere = session(false);
    folds.apply(&mut unfolded_elsewhere);
    assert!(!project_folded(&unfolded_elsewhere));
}

#[test]
fn a_failed_fold_goes_back() {
    let mut folds = Folds::default();
    let mut shown = session(false);
    folds.set(Fold::Project(10), true, Some(&mut shown));
    folds.answered(Fold::Project(10), true, false, Some(&mut shown));
    assert!(!project_folded(&shown));
    let mut stale = session(false);
    folds.apply(&mut stale);
    assert!(!project_folded(&stale));
}

#[test]
fn the_answer_to_an_earlier_click_leaves_the_last_one_pending() {
    let mut folds = Folds::default();
    folds.set(Fold::Project(10), true, None);
    folds.set(Fold::Project(10), false, None);
    folds.answered(Fold::Project(10), true, true, None);
    let mut folded = session(true);
    folds.apply(&mut folded);
    assert!(!project_folded(&folded));
}

#[test]
fn a_fold_sends_the_command_for_its_kind() {
    assert_eq!(Fold::Group(1).args(true), ["collapse", "--group", "1"]);
    assert_eq!(Fold::Pane(40).args(false), ["expand", "--pane", "40"]);
}

#[test]
fn a_section_fold_sends_the_section_by_name() {
    assert_eq!(Fold::Section(Section::Projects).args(true), ["collapse", "--section", "projects"]);
    assert_eq!(Fold::Section(Section::Agents).args(false), ["expand", "--section", "agents"]);
}

#[test]
fn a_section_fold_shows_at_once_and_survives_a_stale_session() {
    let fold = Fold::Section(Section::Projects);
    let mut folds = Folds::default();
    let mut shown = session(false);
    folds.set(fold, true, Some(&mut shown));
    assert!(shown.collapsed_sections.projects);
    let mut stale = session(false);
    folds.apply(&mut stale);
    assert!(stale.collapsed_sections.projects);
    folds.answered(fold, true, true, None);
    let mut unfolded_elsewhere = session(false);
    folds.apply(&mut unfolded_elsewhere);
    assert!(!unfolded_elsewhere.collapsed_sections.projects);
}

#[test]
fn an_optimistic_expansion_and_its_refusal_switch_all_lead_actions_together() {
    let line = crate::test_util::fixture!("flows/startup.jsonl").lines().nth(9).expect("live");
    let mut view: Session = serde_json::from_str(line).expect("session");
    view.projects[0].workspaces[1].tabs[1].panes[0].status = Some("waiting".into());
    let mut side = super::super::SideState::default();
    let key = crate::model::PaneKey::Here(8);
    side.flows.reconcile(&view);
    for fold in [false, true] {
        side.set_fold(Fold::Pane(8), fold, Some(&mut view));
        check_lead(&view, &side.flows, fold);
        side.answer_fold(Fold::Pane(8), fold, true, Some(&mut view));
    }
    side.set_fold(Fold::Pane(8), false, Some(&mut view));
    let mut stale: Session = serde_json::from_str(line).expect("server still folded");
    stale.projects[0].workspaces[1].tabs[1].panes[0].status = Some("waiting".into());
    side.folds.apply(&mut stale);
    side.flows.reconcile(&stale);
    assert_eq!(side.flows.target(&key, 6), None);
    side.answer_fold(Fold::Pane(8), false, false, Some(&mut stale));
    assert_eq!(stale.projects[0].workspaces[1].sidebar_rows(&side.flows).len(), 1);
    assert_eq!(side.flows.target(&key, 6), Some(("pane", 9)));
    assert_eq!(side.flows.status(&key, Some("working")), Some("waiting"));
}

fn check_lead(view: &Session, flows: &crate::model::agent_flows::AgentFlows, fold: bool) {
    let key = crate::model::PaneKey::Here(8);
    let rows = view.projects[0].workspaces[1].sidebar_rows(flows);
    assert_eq!(rows.len(), if fold { 1 } else { 6 });
    assert_eq!(flows.summary(&key).is_some(), fold);
    assert_eq!(flows.target(&key, 6), fold.then_some(("pane", 9)));
    assert_eq!(flows.details(&key, String::new()).contains("Waiting for you"), fold);
    assert_eq!(flows.status(&key, Some("working")), Some(if fold { "waiting" } else { "working" }));
}

fn ready(collapsed: bool) -> (Session, super::super::SideState) {
    let snapshot = |n| {
        let line = crate::test_util::fixture!("flows/startup.jsonl").lines().nth(n).expect("snapshot");
        serde_json::from_str::<Session>(line).expect("session")
    };
    let mut side = super::super::SideState::default();
    side.flows.reconcile(&snapshot(0));
    let mut live = snapshot(9);
    live.projects[0].workspaces[1].tabs[0].panes[0].collapsed = collapsed;
    side.flows.reconcile(&live);
    (live, side)
}

#[test]
fn the_terminal_can_release_the_local_fold_before_the_first_paint() {
    let (mut view, mut side) = ready(false);
    let key = crate::model::PaneKey::Here(8);
    let ticket = side.flows.loading_ticket(&key).expect("paint still due");
    let version = side.flows.revision();
    assert_eq!(side.fold_request(Fold::Pane(8), false, Some(&mut view)), None);
    assert_ne!(side.flows.revision(), version);
    assert_eq!(view.projects[0].workspaces[1].sidebar_rows(&side.flows).len(), 1);
    assert!(side.flows.loading(&key));
    assert!(side.flows.after_paint(ticket));
    assert_eq!(view.projects[0].workspaces[1].sidebar_rows(&side.flows).len(), 6);
}

#[test]
fn a_real_pane_fold_keeps_the_paint_due_whether_the_server_accepts_or_refuses_the_request() {
    check_before_paint(true);
    check_before_paint(false);
}

fn check_before_paint(accepted: bool) {
    let (mut view, mut side) = ready(true);
    let lead = crate::model::PaneKey::Here(8);
    let ticket = side.flows.loading_ticket(&lead).expect("first paint");
    send_expand(&mut side, &mut view, &lead);
    side.answer_fold(Fold::Pane(8), false, accepted, Some(&mut view));
    assert_eq!(side.flows.action_fold(&lead, view.pane(8).expect("leader").collapsed), !accepted);
    assert_eq!(side.flows.loading_ticket(&lead), Some(ticket));
    assert_eq!(view.projects[0].workspaces[1].sidebar_rows(&side.flows).len(), 1);
    assert!(side.flows.after_paint(ticket));
    let rows = view.projects[0].workspaces[1].sidebar_rows(&side.flows);
    assert_eq!(rows.len(), if accepted { 6 } else { 1 });
    assert!(!side.flows.after_paint(ticket));
}

fn send_expand(side: &mut super::super::SideState, view: &mut Session, lead: &crate::model::PaneKey) {
    let command = side.fold_request(Fold::Pane(8), false, Some(view));
    assert_eq!(command, Some(Fold::Pane(8).args(false)));
    assert!(!side.flows.action_fold(lead, view.pane(8).expect("leader").collapsed));
    assert_eq!(view.projects[0].workspaces[1].sidebar_rows(&side.flows).len(), 1);
}
