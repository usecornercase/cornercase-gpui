use serde_json::{Value, json};

use super::*;

fn bot(value: Value) -> Bot {
    serde_json::from_value(value).expect("a bot")
}

#[test]
fn a_bot_with_nothing_going_on_is_idle() {
    assert_eq!(bot(json!({"id": "prs", "state": "idle"})).mood((false, false)), Mood::Idle);
}

#[test]
fn a_bot_answering_you_is_thinking() {
    assert_eq!(bot(json!({"id": "prs", "state": "thinking"})).mood((false, false)), Mood::Thinking);
}

#[test]
fn a_bot_running_a_routine_is_working() {
    assert_eq!(bot(json!({"id": "prs", "state": "idle"})).mood((true, false)), Mood::Working);
}

#[test]
fn a_bot_asking_for_a_secret_is_waiting_for_you() {
    let asks = json!([{"id": 3, "names": ["token"], "about": "to read", "replace": false, "missing": ["token"]}]);
    assert_eq!(bot(json!({"id": "prs", "state": "idle", "asks": asks})).mood((false, false)), Mood::Waiting);
}

#[test]
fn a_bot_whose_last_line_failed_shows_the_error() {
    let last = json!({"kind": "error", "text": "Not logged in", "at": 1});
    assert_eq!(bot(json!({"id": "prs", "state": "idle", "last": last})).mood((false, false)), Mood::Error);
}

#[test]
fn an_answer_you_have_not_read_is_a_success() {
    let last = json!({"kind": "bot", "text": "Done", "at": 1});
    let unread = bot(json!({"id": "prs", "state": "idle", "last": last, "unread": 1}));
    assert_eq!(unread.mood((false, false)), Mood::Success);
}

#[test]
fn an_answer_already_read_leaves_the_bot_idle() {
    let last = json!({"kind": "bot", "text": "Done", "at": 1});
    assert_eq!(bot(json!({"id": "prs", "state": "idle", "last": last})).mood((false, false)), Mood::Idle);
}

#[test]
fn a_bot_on_a_machine_that_is_down_is_offline_whatever_it_was_doing() {
    assert_eq!(bot(json!({"id": "prs", "state": "thinking"})).mood((true, true)), Mood::Offline);
}
