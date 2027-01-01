use super::*;
use crate::test_util::fixture;

fn trace() -> Vec<Session> {
    fixture!("flows/startup.jsonl").lines().map(|line| serde_json::from_str(line).expect("snapshot")).collect()
}

fn keys(s: &Session, flows: &AgentFlows) -> Vec<PaneKey> {
    s.section_agents(&s.project_order(), |_| false, flows).iter().map(PaneKey::from).collect()
}

fn branch(flows: &AgentFlows, key: &PaneKey) -> Option<String> {
    flows.get(key)?.title(true)
}

#[test]
fn each_revision_shows_just_the_real_lead_here_and_on_the_linked_machine() {
    let mut flows = AgentFlows::default();
    let snapshots = trace();
    for s in &snapshots {
        flows.reconcile(s);
        check_groups(s, &flows);
        for key in keys(s, &flows) {
            if let Some(ticket) = flows.loading_ticket(&key) {
                assert!(!flows.after_paint(ticket));
            }
        }
    }
}

fn check_groups(s: &Session, flows: &AgentFlows) {
    let mut wanted = vec![];
    if s.projects[0].workspaces.len() > 1 {
        wanted.push(PaneKey::Here(8));
        assert_eq!(s.projects[0].workspaces[1].sidebar_rows(flows).len(), 1);
    }
    let bench = &s.machines[0];
    if bench.projects[0].workspaces.len() > 1 {
        wanted.push(PaneKey::there(bench, ThereId::heard(7)));
    }
    assert_eq!(keys(s, flows), wanted, "revision {}", s.revision);
    for key in wanted {
        let name = match &key {
            PaneKey::Here(_) => "one",
            PaneKey::There(_) => "two",
        };
        let expected = if s.revision < 10 { "Loading flow…" } else { name };
        assert_eq!(branch(flows, &key).as_deref(), Some(expected), "revision {}", s.revision);
    }
}

#[test]
fn a_new_live_group_waits_for_one_paint_then_expands_without_another_snapshot() {
    let snapshots = trace();
    let mut s = snapshots[9].clone();
    let lead = &mut s.projects[0].workspaces[1].tabs[0].panes[0];
    lead.collapsed = false;
    for tab in &mut s.projects[0].workspaces[1].tabs[1..] {
        tab.panes[0].parent = None;
    }
    let mut flows = AgentFlows::default();
    flows.reconcile(&snapshots[0]);
    flows.reconcile(&s);
    let key = PaneKey::Here(8);
    assert_eq!(branch(&flows, &key).as_deref(), Some("Loading flow…"));
    let frame = flows.loading_ticket(&key).expect("next frame");
    assert!(flows.after_paint(frame));
    assert!(!flows.after_paint(frame));
    assert_eq!(branch(&flows, &key).as_deref(), Some("one"));
    assert_eq!(keys(&s, &flows).len(), 2);
    check_expand(&mut s, &mut flows, &key);
}

fn check_expand(s: &mut Session, flows: &mut AgentFlows, key: &PaneKey) {
    assert!(flows.expand(key));
    flows.reconcile(s);
    assert_eq!(keys(s, flows).len(), 7);
    assert!(!flows.expand(key));
    assert_eq!(flows.get(key).and_then(|team| team.title(false)), None);
    s.projects[0].workspaces[1].tabs[0].panes[0].collapsed = true;
    flows.reconcile(s);
    assert_eq!(keys(s, flows).len(), 2);
}

#[test]
fn a_live_baseline_respects_the_server_fold_across_a_reconnect() {
    let snapshots = trace();
    let mut session = snapshots[10].clone();
    let mut flows = AgentFlows::default();
    flows.reconcile(&session);
    assert_eq!(keys(&session, &flows).len(), 7);
    session.machines[0].state = crate::model::machines::LinkState::Unreachable;
    flows.reconcile(&session);
    assert_eq!(keys(&session, &flows).len(), 7);
    assert!(keys(&session, &flows).iter().all(|k| flows.loading_ticket(k).is_none()));
    flows.reconcile(&snapshots[11]);
    assert!(keys(&session, &flows).iter().all(|k| flows.loading_ticket(k).is_none()));
}

#[test]
fn a_missing_agent_waits_until_an_exit_or_removal_and_keeps_consent_visible() {
    let mut s = trace().remove(2);
    let mut flows = AgentFlows::default();
    let ws = &mut s.projects[0].workspaces[1];
    ws.tabs[1].panes[0].status = Some("waiting".into());
    flows.reconcile(&s);
    let key = PaneKey::Here(8);
    let flow = flows.get(&key).expect("team");
    assert_eq!(flow.attention.as_deref(), Some("waiting"));
    assert_eq!(flow.waiting, Some(PaneKey::Here(9)));
    assert!(flow.loading());
    s.projects[0].workspaces[1].run.as_mut().expect("run").exited.push("role2".into());
    flows.reconcile(&s);
    assert!(flows.get(&key).expect("team").failed);
    assert_eq!(flows.status(&key, None), Some("waiting"));
    assert_eq!(branch(&flows, &key).as_deref(), Some("one"));
    assert!(flows.details(&key, String::new()).contains("Flow needs attention"));
    s.projects[0].workspaces.pop();
    flows.reconcile(&s);
    assert!(flows.get(&key).is_none());
}

#[test]
fn an_unrelated_agent_beside_a_nested_group_keeps_its_place() {
    let mut s = trace().remove(9);
    let ws = &mut s.projects[0].workspaces[1];
    let mut tab = ws.tabs[0].clone();
    tab.panes[0].id = 70;
    tab.panes[0].role = None;
    tab.panes[0].collapsed = false;
    ws.tabs[0].panes[0].parent = Some(70);
    ws.tabs.push(tab);
    let mut flows = AgentFlows::default();
    flows.reconcile(&s);
    assert_eq!(keys(&s, &flows)[..2], [PaneKey::Here(70), PaneKey::Here(8)]);
    let rows = s.projects[0].workspaces[1].sidebar_rows(&flows);
    assert_eq!((rows.len(), rows[1].depth), (2, 1));
}

#[test]
fn switching_runs_between_paint_and_callback_cannot_advance_the_new_team() {
    let mut s = trace().remove(9);
    let mut flows = AgentFlows::default();
    flows.reconcile(&trace()[0]);
    flows.reconcile(&s);
    let old = flows.loading_ticket(&PaneKey::Here(8)).expect("group");
    s.projects[0].workspaces[1].tabs[0].panes[0].id = 77;
    s.projects[0].workspaces[1].branch = Some("other".into());
    flows.reconcile(&s);
    flows.after_paint(old);
    assert!(flows.loading(&PaneKey::Here(77)));
    assert!(flows.get(&PaneKey::Here(8)).is_none());
    let new = flows.loading_ticket(&PaneKey::Here(77)).expect("new frame");
    assert!(flows.after_paint(new));
    assert_eq!(branch(&flows, &PaneKey::Here(77)).as_deref(), Some("other"));
}

#[test]
fn a_branchless_group_never_waits_for_a_terminal_title() {
    let mut s = trace().remove(9);
    let ws = &mut s.projects[0].workspaces[1];
    ws.branch = None;
    ws.tabs[0].panes[0].title = None;
    let mut flows = AgentFlows::default();
    flows.reconcile(&s);
    let key = PaneKey::Here(8);
    assert!(!flows.loading(&key));
    assert_eq!(branch(&flows, &key), None);
    assert_eq!(keys(&s, &flows).len(), 7);
}

#[test]
fn only_the_restarted_server_replaces_its_group_identity() {
    let mut s = trace().remove(9);
    let mut flows = AgentFlows::default();
    flows.reconcile(&s);
    let prior = keys(&s, &flows);
    s.machines[0].boot = "changed".into();
    flows.reconcile(&s);
    let next = keys(&s, &flows);
    assert_eq!(prior.first(), next.first());
    assert_ne!(prior.last(), next.last());
    assert!(flows.get(&prior[1]).is_none());
    assert!(!flows.loading(&next[1]));
}

#[test]
fn two_starts_in_the_same_project_with_the_same_branch_never_capture_a_shell_or_each_other() {
    let mut s = trace().remove(2);
    s.machines.clear();
    let mut duplicate = s.projects[0].workspaces[1].clone();
    duplicate.id = 88;
    for tab in &mut duplicate.tabs {
        tab.id += 100;
        for pane in &mut tab.panes {
            pane.id += 100;
            pane.parent = None;
        }
    }
    s.projects[0].workspaces.push(duplicate);
    let mut flows = AgentFlows::default();
    flows.reconcile(&s);
    assert_eq!(keys(&s, &flows), [PaneKey::Here(8), PaneKey::Here(108)]);
    let lead = &mut s.projects[0].workspaces[2].tabs[0].panes[0];
    lead.agent = Some("test".into());
    assert!(!flows.after_paint(flows.loading_ticket(&PaneKey::Here(108)).expect("starting")));
    flows.reconcile(&s);
    assert!(flows.loading(&PaneKey::Here(8)));
    assert!(!flows.loading(&PaneKey::Here(108)));
    s.projects[0].workspaces.remove(1);
    flows.reconcile(&s);
    assert_eq!(keys(&s, &flows), [PaneKey::Here(108)]);
}

#[test]
fn a_cancelled_or_refused_start_without_members_never_takes_a_slot() {
    let mut s = trace().remove(0);
    let mut flows = AgentFlows::default();
    flows.reconcile(&s);
    s.revision += 1;
    flows.reconcile(&s);
    assert_eq!(keys(&s, &flows), Vec::<PaneKey>::new());
    assert_eq!(keys(&s, &flows), Vec::<PaneKey>::new());
}

#[test]
fn an_arriving_parent_link_does_not_change_membership_or_sweep_up_another_agent() {
    let mut s = trace().remove(2);
    let ws = &mut s.projects[0].workspaces[1];
    let mut other = ws.tabs[1].clone();
    let child = &mut other.panes[0];
    child.id = 71;
    child.parent = None;
    child.role = None;
    ws.tabs.push(other);
    let mut flows = AgentFlows::default();
    for parent in [None, Some(8)] {
        let ws = &mut s.projects[0].workspaces[1];
        ws.tabs[1].panes[0].parent = parent;
        flows.reconcile(&s);
        let rows = s.projects[0].workspaces[1].sidebar_rows(&flows);
        assert_eq!(rows.iter().map(|row| row.pane.id).collect::<Vec<_>>(), [8, 71]);
        assert_eq!(rows[0].children, 5);
    }
}

#[test]
fn coalesced_snapshots_keep_the_first_draw_per_visible_row() {
    let snapshots = trace();
    let mut flows = AgentFlows::default();
    for at in [0, 2, 9] {
        flows.reconcile(&snapshots[at]);
    }
    let here = PaneKey::Here(8);
    let there = PaneKey::there(&snapshots[9].machines[0], ThereId::heard(7));
    assert!(flows.loading(&there));
    assert_eq!(branch(&flows, &here).as_deref(), Some("Loading flow…"));
    let first = flows.loading_ticket(&here).expect("only local group built");
    assert!(flows.after_paint(first));
    assert!(!flows.loading(&here));
    assert!(flows.loading(&there));
    assert_eq!(flows.loading_ticket(&here), None);
    let next = flows.loading_ticket(&there).expect("linked group finally built");
    assert!(flows.after_paint(next));
    assert!(!flows.loading(&there));
}

#[test]
fn two_idle_consent_requests_follow_their_roles_and_clear_on_progress_or_removal() {
    let mut s = trace().remove(2);
    let mut flows = AgentFlows::default();
    let lead = PaneKey::Here(8);
    let workspace = s.projects[0].workspaces[1].id;
    for tab in &mut s.projects[0].workspaces[1].tabs[1..3] {
        tab.panes[0].status = Some("idle".into());
    }
    flows.reconcile(&s);
    flows.consent(&s, workspace, &[9]);
    flows.consent(&s, workspace, &[10]);
    let first = flows.summary(&lead).expect("starting");
    assert_eq!(first.waiting, Some(PaneKey::Here(9)));
    assert_eq!(flows.target(&lead, workspace), Some(("pane", 9)));
    assert_eq!(flows.status(&lead, None), Some("waiting"));
    assert_eq!(s.section_attention(&s.project_order(), |_| false, &flows), Some("waiting"));
    s.projects[0].workspaces[1].tabs[1].panes[0].status = Some("working".into());
    flows.reconcile(&s);
    assert_eq!(flows.summary(&lead).expect("second").waiting, Some(PaneKey::Here(10)));
    s.projects[0].workspaces[1].tabs.remove(2);
    flows.reconcile(&s);
    assert_eq!(flows.summary(&lead).expect("cleared").waiting, None);
}

#[test]
fn an_expanded_lead_keeps_its_own_status_and_target_even_with_blocked_members() {
    let mut s = trace().remove(9);
    s.projects[0].workspaces[1].tabs[0].panes[0].collapsed = false;
    s.projects[0].workspaces[1].tabs[2].panes[0].status = Some("failed".into());
    s.machines[0].projects[0].workspaces[1].tabs[1].panes[0].status = Some("waiting".into());
    let mut flows = AgentFlows::default();
    flows.reconcile(&s);
    let here = PaneKey::Here(8);
    let there = PaneKey::there(&s.machines[0], ThereId::heard(7));
    for key in [here, there] {
        assert!(flows.summary(&key).is_none());
        assert_eq!(flows.target(&key, 6), None);
        assert_eq!(flows.status(&key, Some("working")), Some("working"));
        assert_eq!(flows.details(&key, "lead".into()), "lead");
    }
    assert_eq!(s.section_attention(&s.project_order(), |_| false, &flows), Some("waiting"));
}

fn leave_shell(ws: &mut crate::model::Workspace) {
    ws.tabs[0].panes[0].collapsed = false;
    ws.tabs[1].panes[0].parent = None;
    for tab in &mut ws.tabs {
        tab.panes[0].status = None;
    }
}

#[test]
fn a_failed_shell_can_expand_locally_with_late_links_and_reopen() {
    let mut s = trace().remove(2);
    let mut flows = AgentFlows::default();
    let lead = PaneKey::Here(8);
    leave_shell(&mut s.projects[0].workspaces[1]);
    let role = &mut s.projects[0].workspaces[1].tabs[2].panes[0];
    role.agent = None;
    role.status = None;
    flows.reconcile(&s);
    assert!(flows.loading(&lead));
    s.projects[0].workspaces[1].run.as_mut().expect("live").exited.push("role2".into());
    flows.reconcile(&s);
    assert_eq!(s.section_attention(&s.project_order(), |_| false, &flows), Some("failed"));
    assert!(!flows.loading(&lead));
    assert_eq!(s.agent_children(8, &flows), 4);
    check_recovery(&s, &mut flows, &lead);
}

fn check_recovery(s: &Session, flows: &mut AgentFlows, lead: &PaneKey) {
    assert_eq!(flows.target(lead, 6), Some(("workspace", 6)));
    assert!(flows.expand(lead));
    assert_eq!(flows.target(lead, 6), None);
    let rows = s.projects[0].workspaces[1].sidebar_rows(flows);
    assert_eq!(rows.len(), 5);
    assert!(!rows.iter().any(|row| row.pane.id == 10));
    assert_eq!(flows.status(lead, None), None);
    assert!(flows.details(lead, "shell".into()).contains("Flow needs attention"));
    flows.reconcile(&trace()[9]);
    assert!(!flows.loading(lead));
    assert!(!flows.get(lead).expect("reopened").failed);
}

#[test]
fn a_consent_notice_can_precede_the_workspace_and_cannot_cross_a_reboot() {
    let snapshots = trace();
    let mut flows = AgentFlows::default();
    let lead = PaneKey::Here(8);
    flows.reconcile(&snapshots[0]);
    flows.consent(&snapshots[0], 6, &[9, 10]);
    flows.reconcile(&snapshots[2]);
    assert_eq!(flows.target(&lead, 6), Some(("pane", 9)));
    assert!(flows.details(&lead, "role".into()).starts_with("Waiting for you"));
    let mut restarted = snapshots[2].clone();
    restarted.boot = "different".into();
    flows.reconcile(&restarted);
    assert_eq!(flows.target(&lead, 6), Some(("workspace", 6)));
    assert_eq!(flows.details(&lead, "role".into()), "role");
}

#[test]
fn an_exit_only_on_a_machine_alerts_both_folds_and_clears_on_reopen() {
    let mut s = trace().remove(9);
    s.projects[0].workspaces.pop();
    let key = PaneKey::there(&s.machines[0], ThereId::heard(7));
    let ws = &mut s.machines[0].projects[0].workspaces[1];
    ws.tabs[0].panes[0].collapsed = true;
    ws.run.as_mut().expect("run").exited.push("role2".into());
    let mut flows = AgentFlows::default();
    flows.reconcile(&s);
    assert_eq!(s.section_attention(&s.project_order(), |_| false, &flows), Some("failed"));
    assert_eq!(flows.status(&key, None), Some("failed"));
    s.machines[0].projects[0].workspaces[1].tabs[1].panes[0].status = Some("waiting".into());
    flows.reconcile(&s);
    assert_eq!(s.section_attention(&s.project_order(), |_| false, &flows), Some("waiting"));
    assert_eq!(flows.status(&key, None), Some("waiting"));
    assert!(flows.details(&key, "two".into()).contains("Flow needs attention"));
    flows.reconcile(&trace()[9]);
    assert!(!flows.get(&key).expect("reopened").failed);
}

#[test]
fn readiness_retires_idle_consent_even_when_the_first_paint_is_still_due() {
    let snapshots = trace();
    let mut flows = AgentFlows::default();
    let key = PaneKey::Here(8);
    flows.reconcile(&snapshots[0]);
    flows.reconcile(&snapshots[2]);
    flows.consent(&snapshots[2], 6, &[9]);
    assert_eq!(flows.target(&key, 6), Some(("pane", 9)));
    let mut complete = snapshots[9].clone();
    complete.projects[0].workspaces[1].tabs[1].panes[0].status = Some("idle".into());
    flows.reconcile(&complete);
    let ticket = flows.loading_ticket(&key).expect("before first paint");
    assert_eq!(flows.target(&key, 6), Some(("workspace", 6)));
    assert!(flows.after_paint(ticket));
    assert_eq!(flows.get(&key).expect("team").consent, [0_u64; 0]);
    assert_eq!(flows.target(&key, 6), None);
    assert_eq!(flows.details(&key, "live".into()), "live");
    complete.projects[0].workspaces[1].tabs[1].panes[0].status = Some("waiting".into());
    flows.reconcile(&complete);
    assert_eq!(flows.target(&key, 6), Some(("pane", 9)));
    assert_eq!(flows.status(&key, None), Some("waiting"));
}

#[test]
fn a_live_leader_retires_idle_requests_even_when_a_sibling_fails_in_that_snapshot() {
    let snapshots = trace();
    let mut flows = AgentFlows::default();
    flows.reconcile(&snapshots[0]);
    flows.reconcile(&snapshots[2]);
    flows.consent(&snapshots[2], 6, &[9]);
    let key = PaneKey::Here(8);
    assert_eq!(flows.target(&key, 6), Some(("pane", 9)));
    let mut live = snapshots[9].clone();
    let tabs = &mut live.projects[0].workspaces[1].tabs;
    tabs[1].panes[0].status = Some("idle".into());
    tabs[2].panes[0].status = Some("failed".into());
    for _ in 0..2 {
        flows.reconcile(&live);
        failed_without_request(&live, &flows);
    }
}

fn failed_without_request(view: &Session, flows: &AgentFlows) {
    let key = PaneKey::Here(8);
    let team = flows.get(&key).expect("flow");
    assert_eq!(team.consent, [0_u64; 0]);
    assert_eq!(team.waiting, None);
    assert_eq!(flows.status(&key, None), Some("failed"));
    assert_eq!(view.section_attention(&view.project_order(), |_| false, flows), Some("failed"));
    assert!(flows.details(&key, "live".into()).starts_with("Flow needs attention"));
    assert_eq!(flows.target(&key, 6), Some(("workspace", 6)));
}

#[test]
fn the_live_lead_drops_startup_consent_on_an_exit_but_keeps_a_real_wait() {
    let snapshots = trace();
    let mut flows = AgentFlows::default();
    let key = PaneKey::Here(8);
    flows.reconcile(&snapshots[0]);
    flows.reconcile(&snapshots[2]);
    flows.consent(&snapshots[2], 6, &[9]);
    let mut view = snapshots[9].clone();
    let ws = &mut view.projects[0].workspaces[1];
    ws.run.as_mut().expect("run").exited.push("role2".into());
    ws.tabs[1].panes[0].status = Some("idle".into());
    ws.tabs[2].panes[0].agent = None;
    ws.tabs[2].panes[0].status = None;
    flows.reconcile(&view);
    failed_without_request(&view, &flows);
    assert!(flows.details(&key, String::new()).contains("role2 exited"));
    view.projects[0].workspaces[1].tabs[1].panes[0].status = Some("waiting".into());
    flows.reconcile(&view);
    assert_eq!(flows.status(&key, None), Some("waiting"));
    assert_eq!(flows.target(&key, 6), Some(("pane", 9)));
    assert!(flows.details(&key, String::new()).contains("role2 exited"));
}

#[test]
fn an_idle_request_can_still_block_a_shell_leader_after_another_members_failure() {
    let mut view = trace().remove(2);
    let mut flows = AgentFlows::default();
    let key = PaneKey::Here(8);
    flows.reconcile(&view);
    flows.consent(&view, 6, &[9, 10]);
    let ws = &mut view.projects[0].workspaces[1];
    ws.tabs[1].panes[0].status = Some("idle".into());
    ws.tabs[2].panes[0].status = Some("failed".into());
    assert!(ws.tabs[0].panes[0].agent.is_none());
    flows.reconcile(&view);
    flows.reconcile(&view);
    assert_eq!(flows.get(&key).expect("team").consent, [9]);
    assert_eq!(flows.target(&key, 6), Some(("pane", 9)));
    assert_eq!(flows.status(&key, None), Some("waiting"));
    assert!(flows.details(&key, String::new()).contains("Flow needs attention"));
}
