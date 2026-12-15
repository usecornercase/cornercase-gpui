use super::*;
use crate::model::{AgentRow, PaneInfo};

fn project(order: &AgentOrder, input: &[(u64, usize)]) -> Projection {
    let panes: Vec<_> = input.iter().map(|&(id, _)| PaneInfo { id, ..PaneInfo::default() }).collect();
    let rows: Vec<_> = panes
        .iter()
        .zip(input)
        .map(|(pane, &(_, depth))| SectionRow::Here(AgentRow { pane, workspace: 1, tab: 1, depth, children: 0 }))
        .collect();
    order.project("", &rows)
}

fn order_of(list: &Projection) -> Vec<u64> {
    list.rows
        .iter()
        .map(|&at| match list.key(at) {
            PaneKey::Here(id) => *id,
            PaneKey::There(_) => panic!("a pane here"),
        })
        .collect()
}

fn move_agent(order: &mut AgentOrder, list: &Projection, from: usize, target: u64) {
    assert!(order.move_agent(list, &list.source(from), &PaneKey::Here(target)));
}

#[test]
fn an_upward_drag_can_take_first_place() {
    let input = [(1, 0), (2, 0), (3, 0)];
    let mut order = AgentOrder::default();
    let list = project(&order, &input);
    let land = list.landing(&list.source(2), &PaneKey::Here(1)).expect("landing");
    assert_eq!(land.edge, Edge::Before(0));
    move_agent(&mut order, &list, 2, 1);
    assert_eq!(order_of(&project(&order, &input)), [3, 1, 2]);
    assert_eq!(order.revision(), 1);
}

#[test]
fn a_downward_drag_can_take_last_place() {
    let input = [(1, 0), (2, 0), (3, 0)];
    let mut order = AgentOrder::default();
    let list = project(&order, &input);
    move_agent(&mut order, &list, 0, 3);
    assert_eq!(order_of(&project(&order, &input)), [2, 3, 1]);
}

#[test]
fn the_next_drag_uses_the_displayed_order_for_an_adjacent_move() {
    let input = [(1, 0), (2, 0), (3, 0)];
    let mut order = AgentOrder::default();
    let list = project(&order, &input);
    move_agent(&mut order, &list, 0, 2);
    let list = project(&order, &input);
    assert_eq!(order_of(&list), [2, 1, 3]);
    move_agent(&mut order, &list, 0, 2);
    assert_eq!(order_of(&project(&order, &input)), [1, 2, 3]);
}

#[test]
fn a_parent_moves_with_its_grandchild_past_the_targets_last_descendant() {
    let input = [(1, 0), (2, 1), (3, 2), (4, 0), (5, 1), (6, 2), (7, 0)];
    let mut order = AgentOrder::default();
    let list = project(&order, &input);
    let land = list.landing(&list.source(0), &PaneKey::Here(4)).expect("landing");
    assert_eq!(land.edge, Edge::After { target: 3, last: 5 });
    move_agent(&mut order, &list, 0, 4);
    assert_eq!(order_of(&project(&order, &input)), [4, 5, 6, 1, 2, 3, 7]);
}

#[test]
fn the_insertion_edge_is_on_the_folded_row_when_its_children_are_hidden() {
    let list = project(&AgentOrder::default(), &[(1, 0), (4, 0), (7, 0)]);
    let land = list.landing(&list.source(0), &PaneKey::Here(4)).expect("landing");
    assert_eq!(land.edge, Edge::After { target: 1, last: 1 });
}

#[test]
fn children_can_reorder_within_their_family() {
    let input = [(1, 0), (2, 1), (3, 1), (4, 0), (5, 1)];
    let mut order = AgentOrder::default();
    let list = project(&order, &input);
    move_agent(&mut order, &list, 2, 2);
    assert_eq!(order_of(&project(&order, &input)), [1, 3, 2, 4, 5]);
}

#[test]
fn dropping_on_another_family_leaves_the_order_untouched() {
    let input = [(1, 0), (2, 1), (3, 0), (4, 1)];
    let mut order = AgentOrder::default();
    let list = project(&order, &input);
    assert!(!order.move_agent(&list, &list.source(1), &PaneKey::Here(4)));
    assert_eq!(order.revision(), 0);
    assert_eq!(order_of(&project(&order, &input)), [1, 2, 3, 4]);
}

#[test]
fn a_self_drop_leaves_the_order_untouched() {
    let input = [(1, 0), (2, 0)];
    let mut order = AgentOrder::default();
    let list = project(&order, &input);
    assert!(!order.move_agent(&list, &list.source(0), &PaneKey::Here(1)));
    assert_eq!(order.revision(), 0);
    assert_eq!(order_of(&project(&order, &input)), [1, 2]);
}

#[test]
fn a_drop_with_a_missing_source_or_target_leaves_the_order_untouched() {
    let mut order = AgentOrder::default();
    let before = project(&order, &[(1, 0), (2, 0), (3, 0)]);
    let input = [(1, 0), (3, 0)];
    let list = project(&order, &input);
    assert!(!order.move_agent(&list, &before.source(1), &PaneKey::Here(3)));
    assert!(!order.move_agent(&list, &before.source(0), &PaneKey::Here(2)));
    assert_eq!(order.revision(), 0);
    assert_eq!(order_of(&project(&order, &input)), [1, 3]);
}

#[test]
fn a_drag_stays_in_its_original_family_if_both_rows_were_reparented() {
    let mut order = AgentOrder::default();
    let before = project(&order, &[(1, 0), (2, 1), (3, 1), (4, 0)]);
    let input = [(1, 0), (4, 0), (2, 1), (3, 1)];
    let list = project(&order, &input);
    assert!(!order.move_agent(&list, &before.source(1), &PaneKey::Here(3)));
    assert_eq!(order.revision(), 0);
    assert_eq!(order_of(&project(&order, &input)), [1, 4, 2, 3]);
}
