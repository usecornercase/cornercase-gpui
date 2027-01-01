use super::*;
use crate::model::{MachineSeen, PaneInfo, PaneThere, ThereId, ViewInfo};
use crate::test_util::fixture;

#[test]
fn a_child_names_its_place_only_when_it_works_elsewhere() {
    let pane = PaneInfo::default();
    let row = |workspace: u64, depth: usize| {
        SectionRow::Here(AgentRow { pane: &pane, workspace, tab: 0, depth, children: 0 })
    };
    let rows = [row(1, 0), row(1, 1), row(2, 1), row(2, 2), row(1, 0), row(3, 0)];
    assert_eq!(places_shown(&rows).collect::<Vec<_>>(), [true, false, true, false, true, true]);
}

fn measured_rows() -> [Bounds<Pixels>; 3] {
    [
        Bounds::new(point(px(10.), px(12.)), size(px(120.), px(27.))),
        Bounds::new(point(px(22.), px(40.)), size(px(108.), px(20.))),
        Bounds::new(point(px(34.), px(61.)), size(px(96.), px(32.))),
    ]
}

fn viewport(top: f32, height: f32) -> Bounds<Pixels> {
    Bounds::new(point(px(0.), px(top)), size(px(200.), px(height)))
}

#[test]
fn the_line_uses_the_targets_indent_and_the_last_descendants_measured_edge() {
    let line = line_bounds(Edge::After { target: 0, last: 2 }, &measured_rows(), viewport(0., 100.));
    assert_eq!(line, Bounds::new(point(px(10.), px(92.)), size(px(120.), px(2.))));
}

#[test]
fn the_upward_cue_stays_inside_the_viewport_when_the_target_is_partly_scrolled_out() {
    let line = line_bounds(Edge::Before(0), &measured_rows(), viewport(18., 42.));
    assert_eq!(line, Bounds::new(point(px(10.), px(18.)), size(px(120.), px(2.))));
}

#[test]
fn the_downward_cue_uses_the_bottom_edge_when_the_subtree_is_taller_than_the_viewport() {
    let line = line_bounds(Edge::After { target: 0, last: 2 }, &measured_rows(), viewport(18., 42.));
    assert_eq!(line, Bounds::new(point(px(10.), px(58.)), size(px(120.), px(2.))));
}

#[test]
fn a_boundary_on_the_viewport_edge_keeps_the_cues_full_height() {
    let line = line_bounds(Edge::Before(1), &measured_rows(), viewport(40., 42.));
    assert_eq!(line, Bounds::new(point(px(22.), px(40.)), size(px(108.), px(2.))));
}

fn session() -> Session {
    serde_json::from_str(fixture!("machines/agents_status.json")).expect("session with agents")
}

fn rows(session: &Session) -> Vec<SectionRow<'_>> {
    session.section_agents(&session.project_order(), |_| false, &crate::model::agent_flows::AgentFlows::default())
}

fn there(session: &Session, name: &str, pane: u64) -> PaneKey {
    let seen = session.machine(name).expect("machine");
    PaneKey::There(PaneThere { machine: seen.name.clone(), boot: seen.boot.clone(), pane: ThereId::heard(pane) })
}

fn local_pane(session: &mut Session, id: u64) -> &mut PaneInfo {
    let tabs = session.projects.iter_mut().flat_map(|p| &mut p.workspaces).flat_map(|w| &mut w.tabs);
    tabs.flat_map(|tab| &mut tab.panes).find(|pane| pane.id == id).expect("pane here")
}

fn machine_pane(session: &mut Session, id: u64) -> &mut PaneInfo<ThereId> {
    let workspaces = session.machines[0].projects.iter_mut().flat_map(|p| &mut p.workspaces);
    let tabs = workspaces.flat_map(|ws| &mut ws.tabs);
    tabs.flat_map(|tab| &mut tab.panes).find(|pane| pane.id == ThereId::heard(id)).expect("pane there")
}

fn source(list: &Projection, key: &PaneKey) -> Source {
    let at = list.rows.iter().copied().find(|&at| list.key(at) == key).expect("agent in list");
    list.source(at)
}

fn move_agent(order: &mut AgentOrder, session: &Session, from: &PaneKey, to: &PaneKey) {
    order.reconcile(session);
    let list = order.project(&session.boot, &rows(session));
    assert!(order.move_agent(&list, &source(&list, from), to));
}

fn displayed<'a>(session: &Session, order: &AgentOrder, rows: &'a [SectionRow<'a>]) -> Vec<&'a SectionRow<'a>> {
    order.project(&session.boot, rows).rows.into_iter().map(|at| &rows[at]).collect()
}

fn keys(rows: &[&SectionRow<'_>]) -> Vec<PaneKey> {
    rows.iter().map(|&row| PaneKey::from(row)).collect()
}

fn tree(session: &Session) -> Vec<(u64, u64, Vec<u64>)> {
    session
        .projects
        .iter()
        .flat_map(|p| p.workspaces.iter().map(|ws| (p.id, ws.id, ws.tabs.iter().map(|tab| tab.id).collect())))
        .collect()
}

#[test]
fn equal_pane_ids_on_two_machines_and_here_can_move_independently() {
    let mut session = session();
    session.machines.push(MachineSeen { name: "lab".into(), ..session.machines[0].clone() });
    let lab = there(&session, "lab", 9);
    let vps = there(&session, "vps", 9);
    let here = PaneKey::Here(9);
    let mut order = AgentOrder::default();
    move_agent(&mut order, &session, &lab, &here);
    move_agent(&mut order, &session, &vps, &lab);
    let rows = rows(&session);
    let displayed = displayed(&session, &order, &rows);
    assert_eq!(
        keys(&displayed[..8]),
        [
            PaneKey::Here(11),
            vps,
            there(&session, "vps", 13),
            there(&session, "vps", 20),
            lab,
            there(&session, "lab", 13),
            there(&session, "lab", 20),
            here,
        ]
    );
    assert_eq!(displayed[..8].iter().map(|r| r.depth()).collect::<Vec<_>>(), [0, 0, 1, 1, 0, 1, 1, 0]);
}

#[test]
fn selecting_by_identity_and_the_tree_are_independent_of_agents_order() {
    let mut session = session();
    session.view = Some(ViewInfo { shown: Shown { pane: Some(11), ..Shown::default() }, ..ViewInfo::default() });
    let before = tree(&session);
    let projects = session.project_order();
    let mut order = AgentOrder::default();
    move_agent(&mut order, &session, &PaneKey::Here(11), &there(&session, "vps", 9));
    let rows = rows(&session);
    let displayed = displayed(&session, &order, &rows);
    assert_eq!(
        &keys(&displayed)[..5],
        [
            PaneKey::Here(9),
            there(&session, "vps", 9),
            there(&session, "vps", 13),
            there(&session, "vps", 20),
            PaneKey::Here(11),
        ]
    );
    assert!(matches!(displayed[4], SectionRow::Here(row) if Some(row.pane.id) == session.shown().pane));
    assert_eq!(session.project_order(), projects);
    assert_eq!(tree(&session), before);
}

#[test]
fn a_fold_restores_the_saved_child_order_when_opened_again() {
    let mut session = session();
    let mut order = AgentOrder::default();
    move_agent(&mut order, &session, &there(&session, "vps", 20), &there(&session, "vps", 13));
    let check = |session: &Session, order: &AgentOrder| {
        let rows = rows(session);
        let displayed = displayed(session, order, &rows);
        assert_eq!(&keys(&displayed)[3..5], [there(session, "vps", 20), there(session, "vps", 13)]);
        assert_eq!(places_shown(displayed).collect::<Vec<_>>()[2..5], [true, true, false]);
    };
    check(&session, &order);
    machine_pane(&mut session, 9).collapsed = true;
    order.reconcile(&session);
    {
        let rows = rows(&session);
        let displayed = displayed(&session, &order, &rows);
        let SectionRow::There(parent) = displayed[2] else { panic!("parent on vps") };
        assert_eq!(parent.children, 2);
        assert_eq!(parent.hidden.len(), 2);
        let active = parent.hidden.iter().find(|child| child.pane.id == ThereId::heard(13)).expect("hidden");
        assert!(parent.lit_by(&active.place()));
    }
    machine_pane(&mut session, 9).collapsed = false;
    order.reconcile(&session);
    assert_eq!(order.revision(), 1);
    check(&session, &order);
}

#[test]
fn an_agent_in_a_leaving_workspace_cannot_supply_a_drop_endpoint() {
    let session = session();
    let leaving = there(&session, "vps", 9);
    let here = PaneKey::Here(11);
    let mut order = AgentOrder::default();
    move_agent(&mut order, &session, &leaving, &here);
    let list = order.project(&session.boot, &rows(&session));
    let drag = source(&list, &leaving);
    let filtered = session.section_agents(
        &session.project_order(),
        |aim| aim.workspace == ThereId::heard(7),
        &crate::model::agent_flows::AgentFlows::default(),
    );
    let filtered_list = order.project(&session.boot, &filtered);
    assert!(!order.move_agent(&filtered_list, &drag, &here));
    assert!(!order.move_agent(&filtered_list, &source(&list, &here), &leaving));
    assert_eq!(order.revision(), 1);
    let fresh = order.project(&session.boot, &rows(&session));
    assert_eq!(fresh.key(fresh.rows[0]), &leaving);
}

#[test]
fn a_failed_close_restores_hidden_agents_to_their_slots_after_a_visible_swap() {
    let session = session();
    let (here, other) = (PaneKey::Here(11), PaneKey::Here(9));
    let leaving = there(&session, "vps", 9);
    let mut order = AgentOrder::default();
    move_agent(&mut order, &session, &leaving, &here);
    let filtered = session.section_agents(
        &session.project_order(),
        |aim| aim.workspace == ThereId::heard(7),
        &crate::model::agent_flows::AgentFlows::default(),
    );
    let filtered_list = order.project(&session.boot, &filtered);
    assert!(order.move_agent(&filtered_list, &source(&filtered_list, &here), &other));
    order.reconcile(&session);
    let rows = rows(&session);
    assert_eq!(
        keys(&displayed(&session, &order, &rows)),
        [
            leaving,
            there(&session, "vps", 13),
            there(&session, "vps", 20),
            other,
            here,
            there(&session, "vps", 11),
            there(&session, "vps", 18),
        ]
    );
}

#[test]
fn a_new_primary_boot_discards_order_and_refuses_an_old_drag() {
    let mut session = session();
    let mut order = AgentOrder::default();
    let (here, target) = (PaneKey::Here(9), PaneKey::Here(11));
    move_agent(&mut order, &session, &here, &target);
    let old = order.project(&session.boot, &rows(&session));
    let drag = source(&old, &here);
    session.boot.push_str("-new");
    order.reconcile(&session);
    let current = order.project(&session.boot, &rows(&session));
    assert_eq!(current.key(current.rows[0]), &target);
    assert!(!order.move_agent(&current, &drag, &target));
    assert_eq!(order.revision(), 2);
}

#[test]
fn a_restarted_machine_loses_its_positions_and_healthy_siblings_keep_theirs() {
    let mut session = session();
    let mut order = AgentOrder::default();
    let (first, second) = (PaneKey::Here(9), PaneKey::Here(11));
    let vps = there(&session, "vps", 9);
    move_agent(&mut order, &session, &first, &second);
    move_agent(&mut order, &session, &vps, &first);
    let old = order.project(&session.boot, &rows(&session));
    let drag = source(&old, &vps);
    session.machines[0].boot.push_str("-new");
    order.reconcile(&session);
    let current = order.project(&session.boot, &rows(&session));
    assert_eq!(current.key(current.rows[0]), &first);
    assert_eq!(current.key(current.rows[1]), &second);
    assert_eq!(current.key(current.rows[2]), &there(&session, "vps", 9));
    assert!(!order.move_agent(&current, &drag, &first));
    assert_eq!(order.revision(), 3);
}

#[test]
fn a_status_and_title_refresh_keeps_the_order_and_a_held_drag() {
    let mut session = session();
    let mut order = AgentOrder::default();
    let (first, second) = (PaneKey::Here(9), PaneKey::Here(11));
    move_agent(&mut order, &session, &first, &second);
    let old = order.project(&session.boot, &rows(&session));
    let drag = source(&old, &first);
    let pane = local_pane(&mut session, 9);
    pane.status = Some("working".into());
    pane.title = Some("Renamed agent".into());
    session.revision += 1;
    order.reconcile(&session);
    let rows = rows(&session);
    let current = order.project(&session.boot, &rows);
    assert!(matches!(&rows[current.rows[0]], SectionRow::Here(row)
        if row.pane.id == 9 && row.pane.status.as_deref() == Some("working")
        && row.pane.title.as_deref() == Some("Renamed agent")));
    assert_eq!(order.revision(), 1);
    assert!(order.move_agent(&current, &drag, &second));
}

#[test]
fn a_new_agent_joins_the_end_of_the_saved_siblings() {
    let mut session = session();
    let mut order = AgentOrder::default();
    move_agent(&mut order, &session, &PaneKey::Here(9), &PaneKey::Here(11));
    local_pane(&mut session, 1).agent = Some("claude".into());
    order.reconcile(&session);
    let list = order.project(&session.boot, &rows(&session));
    assert_eq!(list.key(*list.rows.last().expect("last agent")), &PaneKey::Here(1));
}

#[test]
fn a_closed_agent_loses_its_saved_position() {
    let mut session = session();
    let mut order = AgentOrder::default();
    move_agent(&mut order, &session, &PaneKey::Here(9), &PaneKey::Here(11));
    let pane = local_pane(&mut session, 9);
    pane.agent = None;
    order.reconcile(&session);
    assert_eq!(order.revision(), 2);
    local_pane(&mut session, 9).agent = Some("claude".into());
    let list = order.project(&session.boot, &rows(&session));
    assert_eq!(list.key(*list.rows.last().expect("last agent")), &PaneKey::Here(9));
}

#[test]
fn the_same_drag_slot_turns_from_loading_to_a_group_at_its_saved_position() {
    let trace = fixture!("flows/startup.jsonl");
    let mut order = AgentOrder::default();
    let mut flows = crate::model::agent_flows::AgentFlows::default();
    for line in trace.lines() {
        let session: Session = serde_json::from_str(line).expect("a session");
        flows.reconcile(&session);
        order.reconcile(&session);
        let rows = session.section_agents(&session.project_order(), |_| false, &flows);
        if rows.len() != 2 {
            continue;
        }
        let list = order.project(&session.boot, &rows);
        let first = list.key(list.rows[0]);
        if order.revision() == 0 {
            assert_eq!(first, &PaneKey::Here(8));
            assert!(order.move_agent(&list, &list.source(1), first));
        } else {
            assert!(matches!(first, PaneKey::There(_)));
            assert_eq!(list.key(list.rows[1]), &PaneKey::Here(8));
        }
    }
    assert_eq!(order.revision(), 1);
}
