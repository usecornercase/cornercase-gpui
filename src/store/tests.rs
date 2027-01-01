use super::{Choices, PanelKind, editor_command};
use crate::model::bots::BotKey;
use crate::model::place::{Moved, Showing};
use crate::model::{MachinePlace, MachineSeen, ThereWorkspace};

#[test]
fn quotes_the_path_for_the_editor() {
    assert_eq!(editor_command("src/a b.rs", 7), "${VISUAL:-${EDITOR:-vi}} +7 'src/a b.rs'");
    assert_eq!(editor_command("it's.txt", 1), r"${VISUAL:-${EDITOR:-vi}} +1 'it'\''s.txt'");
}

#[test]
fn the_queue_and_the_dock_share_one_counter_even_if_the_user_ends_where_they_started() {
    let choices = Choices::default();
    let queue = choices.clone();
    let mut dock = None;
    assert!(!choices.dock(&mut dock, None));
    assert_eq!(queue.current(), 0);
    queue.moved();
    assert_eq!(choices.current(), 1);
    assert!(choices.dock(&mut dock, Some(PanelKind::Files)));
    assert!(choices.dock(&mut dock, None));
    assert_eq!(dock, None);
    assert_eq!(queue.current(), 3);
    choices.dock(&mut dock, Some(PanelKind::Files));
    choices.dock(&mut dock, Some(PanelKind::Files));
    choices.dock(&mut dock, Some(PanelKind::Flow));
    assert_eq!(queue.current(), 6);
    assert_eq!(Choices::default().current(), 0);
}

#[test]
fn picking_a_machine_or_bot_counts_but_following_it_or_returning_here_automatically_does_not() {
    let choices = Choices::default();
    let machine = MachineSeen::default();
    let mut workspace = ThereWorkspace::default();
    let place = MachinePlace::at(&machine, &workspace, None);
    let showing = choices.select(Showing::Local, Moved::Machine(place));
    workspace.name = "renamed".into();
    let refreshed = MachinePlace::at(&machine, &workspace, None);
    let same = choices.select(showing, Moved::Machine(refreshed));
    assert_eq!(choices.current(), 1);
    let local = choices.select(same, Moved::Local);
    assert_eq!(choices.current(), 1);
    let bots = choices.select(local, Moved::Bots);
    let chat = choices.select(bots, Moved::Bot(BotKey::here("one")));
    let refreshed = choices.select(chat, Moved::Bot(BotKey::here("one")));
    assert_eq!(choices.current(), 3);
    let second = choices.select(refreshed, Moved::Bot(BotKey::here("two")));
    assert_eq!(choices.select(second, Moved::Local), Showing::Local);
    assert_eq!(choices.current(), 4);
}

#[test]
fn a_local_agent_start_selects_a_view_while_an_unfocused_command_preserves_it() {
    let choices = Choices::default();
    let start = crate::dialogs::start_in(&["--workspace", "3"]);
    assert!(choices.dispatch_job(&super::scoped_to(Some(31), start)));
    assert_eq!(choices.current(), 1);
    let background = super::args(&["start", "--workspace", "3", "--placed"]);
    assert!(!choices.dispatch_job(&super::scoped_to(Some(31), background)));
    assert_eq!(choices.current(), 1);
}
