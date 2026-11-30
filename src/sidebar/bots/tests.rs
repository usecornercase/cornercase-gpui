use super::*;
use crate::model::bots::Home;

fn bot(id: &str, home: &Home) -> Bot {
    Bot { id: id.into(), name: id.into(), home: home.clone(), ..Bot::default() }
}

fn seen(name: &str) -> MachineSeen {
    MachineSeen { name: name.into(), ..MachineSeen::default() }
}

fn names(groups: &[Group]) -> Vec<(Option<String>, Vec<String>)> {
    groups
        .iter()
        .map(|group| {
            let machine = group.machine.as_ref().map(|heading| heading.name.clone());
            (machine, group.bots.iter().map(|bot| bot.id.clone()).collect())
        })
        .collect()
}

#[test]
fn this_computers_bots_come_first_under_their_own_heading_beside_a_machines() {
    let (vps, here) = (Home::Machine("vps".into()), [bot("prs", &Home::Here)]);
    let there = [bot("ops", &vps)];
    let groups = bot_groups(&here, vec![(&seen("vps"), &there[..], None)]);
    let expected =
        [(Some(THIS_COMPUTER.to_string()), vec!["prs".to_string()]), (Some("vps".into()), vec!["ops".to_string()])];
    assert_eq!(names(&groups), expected);
}

#[test]
fn this_computers_bots_alone_have_no_heading() {
    let groups = bot_groups(&[bot("prs", &Home::Here)], Vec::new());
    assert_eq!(names(&groups), [(None, vec!["prs".to_string()])]);
}

#[test]
fn a_machine_with_no_bot_has_no_heading() {
    let vps = seen("vps");
    assert_eq!(bot_groups(&[], vec![(&vps, &[], None)]), Vec::new());
}

#[test]
fn the_machines_keep_the_order_they_are_given() {
    let (a, b) = (Home::Machine("a".into()), Home::Machine("b".into()));
    let (on_b, on_a) = ([bot("x", &b)], [bot("y", &a)]);
    let groups = bot_groups(&[], vec![(&seen("b"), &on_b[..], None), (&seen("a"), &on_a[..], None)]);
    let order: Vec<_> = groups.iter().filter_map(|group| group.machine.as_ref().map(|h| h.name.clone())).collect();
    assert_eq!(order, ["b", "a"]);
}

#[test]
fn a_down_machine_carries_its_note() {
    let there = [bot("ops", &Home::Machine("vps".into()))];
    let groups = bot_groups(&[], vec![(&seen("vps"), &there[..], Some("vps unreachable".into()))]);
    assert_eq!(groups[0].note.as_deref(), Some("vps unreachable"));
}

#[test]
fn the_wait_for_linked_bots_shows_only_in_a_window_on_another_server_with_machines() {
    assert_eq!(linked_bots_wait(None, 2), None);
    assert_eq!(linked_bots_wait(Some("devbox"), 0), None);
    let said = linked_bots_wait(Some("devbox"), 1).expect("a line");
    assert!(said.contains("linked from devbox") && said.ends_with(MACHINE_BOTS_ISSUE), "{said}");
}

fn row_of(shown: bool, unread: Option<usize>) -> RowState {
    RowState { shown, unread, busy: false, hovered: false }
}

#[test]
fn a_rows_dim_words_are_muted() {
    let (quiet, state) = (bot("prs", &Home::Here), row_of(false, None));
    assert_eq!(time_ink(&state), colours::muted());
    assert_eq!(preview(&quiet, &state).1, colours::muted());
}

#[test]
fn the_shown_rows_dim_words_are_soft_over_its_tint() {
    let (quiet, state) = (bot("prs", &Home::Here), row_of(true, None));
    assert_eq!(time_ink(&state), colours::soft());
    assert_eq!(preview(&quiet, &state).1, colours::soft());
}

#[test]
fn an_unread_rows_time_takes_the_accent_ink() {
    assert_eq!(time_ink(&row_of(false, Some(2))), colours::accent());
}
