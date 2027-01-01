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
    s.version = "0.13.71".into();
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
    s.version = "0.13.71".into();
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
    s.version = "0.13.71".into();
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
    restarted.version = "0.13.71".into();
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

#[test]
fn local_survivors_are_accessible_unless_the_snapshot_guarantees_exit_reports() {
    let mut session = trace().remove(9);
    session.machines.clear();
    let lead = &mut session.projects[0].workspaces[1].tabs[0].panes[0];
    lead.agent = None;
    lead.status = None;
    lead.collapsed = false;
    let key = PaneKey::Here(8);
    for (release, loading, count) in [("0.13.70", false, 6), ("0.13.71", true, 1), ("", false, 6)] {
        session.version = release.into();
        let mut flows = AgentFlows::default();
        flows.reconcile(&session);
        assert_eq!(flows.loading(&key), loading, "{release}");
        assert_eq!(keys(&session, &flows).len(), count, "{release}");
        assert_eq!(flows.folded(&key, false), loading);
        assert!(flows.folded(&key, true));
        assert!(!flows.get(&key).expect("team").failed);
    }
}

fn linked_shell(relay: &str, boot: &str) -> (Session, PaneKey) {
    let mut session = trace().remove(9);
    session.version = relay.into();
    session.projects[0].workspaces.pop();
    let seen = &mut session.machines[0];
    seen.boot = boot.into();
    let lead = &mut seen.projects[0].workspaces[1].tabs[0].panes[0];
    lead.agent = None;
    lead.status = None;
    lead.collapsed = false;
    let key = PaneKey::there(seen, ThereId::heard(7));
    (session, key)
}

fn linked_launch(revision: usize) -> Session {
    let line = fixture!("flows/startup.jsonl").lines().nth(revision - 1).expect("recorded revision");
    let mut snapshot: serde_json::Value = serde_json::from_str(line).expect("view");
    snapshot["version"] = "0.14.36".into();
    snapshot["projects"] = serde_json::json!([]);
    let tabs = snapshot["machines"][0]["projects"][0]["workspaces"][1]["tabs"].as_array_mut().expect("team");
    for tab in tabs {
        let pane = &mut tab["panes"][0];
        if pane["status"] == "working" {
            let since = if pane["id"] == 7 { "2027-01-01T18:16:35.261Z" } else { "2027-01-01T18:16:04.931Z" };
            pane["since"] = since.into();
        }
    }
    serde_json::from_value(snapshot).expect("session with linked statuses")
}

fn check_placeholder(session: &Session, flows: &AgentFlows, key: &PaneKey) -> u64 {
    assert_eq!(keys(session, flows).as_slice(), std::slice::from_ref(key));
    assert_eq!(branch(flows, key).as_deref(), Some("Loading flow…"));
    assert!(!flows.get(key).expect("team").failed);
    flows.loading_ticket(key).expect("placeholder")
}

fn check_linked_fold(session: &Session, flows: &mut AgentFlows, key: &PaneKey) {
    assert_eq!(keys(session, flows).as_slice(), std::slice::from_ref(key));
    assert_eq!(branch(flows, key).as_deref(), Some("two"));
    assert!(flows.folded(key, false));
    assert!(flows.expand(key));
    assert_eq!(keys(session, flows).len(), 6);
}

#[test]
fn joining_a_linked_launch_with_status_timestamps_waits_for_both_paint_and_leader() {
    let start = linked_launch(5);
    let live = linked_launch(10);
    let key = PaneKey::there(&start.machines[0], ThereId::heard(7));
    for paint_first in [true, false] {
        let mut flows = AgentFlows::default();
        flows.reconcile(&start);
        let frame = check_placeholder(&start, &flows, &key);
        if paint_first {
            assert!(!flows.after_paint(frame));
            assert!(flows.loading(&key));
        }
        flows.reconcile(&live);
        if !paint_first {
            assert_eq!(check_placeholder(&live, &flows, &key), frame);
            assert!(flows.after_paint(frame));
        }
        check_linked_fold(&live, &mut flows, &key);
    }
}

fn stamp_member(session: &mut Session) {
    session.machines[0].projects[0].workspaces[1].tabs[1].panes[0].since = Some("2027-01-01T18:16:04.931Z".into());
}

#[test]
fn a_status_timestamp_still_needs_a_known_relay_that_reports_exits() {
    for relay in ["0.13.70", "unknown"] {
        let (mut session, key) = linked_shell(relay, "remote");
        stamp_member(&mut session);
        let mut flows = AgentFlows::default();
        flows.reconcile(&session);
        assert!(!flows.loading(&key));
        assert_eq!(keys(&session, &flows).len(), 6);
    }
}

#[test]
fn only_a_nonblank_timestamp_with_a_status_counts_even_outside_the_run() {
    let stamp = "2027-01-01T18:16:04.931Z";
    let cases = [(None, stamp, false), (Some("working"), "  ", false), (Some("working"), stamp, true)];
    for (status, since, loading) in cases {
        let (mut session, key) = linked_shell("0.14.36", "remote");
        let pane = &mut session.machines[0].projects[0].workspaces[0].tabs[0].panes[0];
        pane.status = status.map(str::to_owned);
        pane.since = Some(since.into());
        let mut flows = AgentFlows::default();
        flows.reconcile(&session);
        assert_eq!(flows.loading(&key), loading);
    }
}

#[test]
fn an_exit_on_the_observed_team_ends_a_linked_launch_with_status_timestamps() {
    let mut session = linked_launch(5);
    let key = PaneKey::there(&session.machines[0], ThereId::heard(7));
    let mut flows = AgentFlows::default();
    flows.reconcile(&session);
    assert!(flows.loading(&key));
    let ws = &mut session.machines[0].projects[0].workspaces[1];
    ws.run.as_mut().expect("run").exited.push("orchestrator".into());
    flows.reconcile(&session);
    assert!(!flows.loading(&key));
    assert_eq!(flows.get(&key).expect("team").exited_role.as_deref(), Some("orchestrator"));
    assert!(flows.expand(&key));
    assert_eq!(keys(&session, &flows).len(), 6);
}

#[test]
fn a_machine_without_proof_of_exit_reports_exposes_survivors_through_old_and_new_relays() {
    for relay in ["0.13.70", "0.13.71", "0.14.36", "unknown"] {
        let (mut session, key) = linked_shell(relay, "remote");
        let mut flows = AgentFlows::default();
        flows.reconcile(&session);
        assert_eq!(keys(&session, &flows).len(), 6, "{relay}");
        assert!(!flows.loading(&key));
        assert!(!flows.get(&key).expect("team").failed);
        assert!(flows.loading_ticket(&key).is_none());
        session.machines[0].projects[0].workspaces[1].tabs[0].panes[0].collapsed = true;
        flows.reconcile(&session);
        assert_eq!(keys(&session, &flows), [key]);
    }
}

fn another_run_reports_an_exit(session: &mut Session) {
    let other = &mut session.machines[0].projects[0].workspaces[0];
    other.run = Some(WorkspaceRun { exited: vec!["peer".into()] });
}

#[test]
fn evidence_from_a_different_machine_cannot_hide_a_team() {
    for evidence in [another_run_reports_an_exit, stamp_member] {
        check_separate_machines(evidence);
    }
}

fn check_separate_machines(evidence: fn(&mut Session)) {
    let (mut session, key) = linked_shell("0.13.71", "same");
    let (mut other, _) = linked_shell("0.13.71", "same");
    evidence(&mut other);
    let mut machine = other.machines.remove(0);
    machine.name = "elsewhere".into();
    session.machines.push(machine);
    let mut flows = AgentFlows::default();
    flows.reconcile(&session);
    assert!(!flows.loading(&key));
    let other_key = PaneKey::there(&session.machines[1], ThereId::heard(7));
    assert!(flows.loading(&other_key));
}

#[test]
fn an_observed_linked_start_waits_for_the_lead_even_without_exit_evidence() {
    let snapshots = trace();
    let mut flows = AgentFlows::default();
    flows.reconcile(&snapshots[0]);
    let (session, key) = linked_shell("0.13.70", &snapshots[0].machines[0].boot);
    flows.reconcile(&session);
    assert_eq!(keys(&session, &flows).as_slice(), std::slice::from_ref(&key));
    let ticket = flows.loading_ticket(&key).expect("placeholder");
    assert!(!flows.after_paint(ticket));
    flows.reconcile(&session);
    assert!(flows.loading(&key));
    flows.reconcile(&snapshots[9]);
    assert!(!flows.loading(&key));
    assert!(flows.folded(&key, false));
}

#[test]
fn a_linked_exit_in_the_same_snapshot_proves_that_both_servers_report_exits() {
    let (mut session, key) = linked_shell("0.13.71", "remote");
    another_run_reports_an_exit(&mut session);
    let mut flows = AgentFlows::default();
    flows.reconcile(&session);
    assert_eq!(keys(&session, &flows).as_slice(), std::slice::from_ref(&key));
    assert!(flows.loading(&key));
    let frame = flows.loading_ticket(&key).expect("first paint");
    assert!(!flows.after_paint(frame));
    session.machines[0].projects[0].workspaces[1].tabs[0].panes[0].agent = Some("test".into());
    flows.reconcile(&session);
    assert!(!flows.loading(&key));
    assert!(flows.folded(&key, false));
    assert!(flows.expand(&key));
    assert_eq!(keys(&session, &flows).len(), 6);
}

#[test]
fn a_machine_reboot_uses_only_evidence_in_the_new_snapshot_in_either_order() {
    for evidence in [another_run_reports_an_exit, stamp_member] {
        check_reboots(evidence);
    }
}

fn check_reboots(evidence: fn(&mut Session)) {
    let mut flows = AgentFlows::default();
    for (boot, reports) in [("before", true), ("new", false), ("again", true)] {
        let (mut session, key) = linked_shell("0.13.71", boot);
        if reports {
            evidence(&mut session);
        }
        flows.reconcile(&session);
        assert_eq!(flows.loading(&key), reports);
        if let Some(frame) = flows.loading_ticket(&key) {
            assert!(!flows.after_paint(frame));
        }
        session.revision += 1;
        flows.reconcile(&session);
        assert_eq!(keys(&session, &flows).len(), if reports { 1 } else { 6 });
        assert_eq!(flows.loading(&key), reports);
    }
}

#[test]
fn late_evidence_keeps_the_choice_and_only_marks_the_affected_team() {
    for evidence in [another_run_reports_an_exit, stamp_member] {
        check_late_evidence(evidence);
    }
}

fn check_late_evidence(evidence: fn(&mut Session)) {
    let (mut session, key) = linked_shell("0.13.71", "remote");
    let mut flows = AgentFlows::default();
    flows.reconcile(&session);
    assert_eq!(keys(&session, &flows).len(), 6);
    evidence(&mut session);
    flows.reconcile(&session);
    assert_eq!(keys(&session, &flows).len(), 6);
    assert!(!flows.get(&key).expect("team").failed);
    let ws = &mut session.machines[0].projects[0].workspaces[1];
    ws.run.as_mut().expect("run").exited.push("orchestrator".into());
    flows.reconcile(&session);
    assert!(flows.get(&key).expect("team").failed);
    assert_eq!(keys(&session, &flows).len(), 6);
}

#[test]
fn a_new_launch_on_an_older_server_still_waits_for_the_lead() {
    let snapshots = trace();
    let mut session = snapshots[2].clone();
    session.machines.clear();
    session.version = "0.13.70".into();
    let mut flows = AgentFlows::default();
    flows.reconcile(&snapshots[0]);
    flows.reconcile(&session);
    let key = PaneKey::Here(8);
    assert!(flows.loading(&key));
    assert_eq!(keys(&session, &flows), [key]);
}
