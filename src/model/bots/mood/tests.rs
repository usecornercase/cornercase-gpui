use serde_json::{Value, json};

use super::*;

fn bot(value: Value) -> Bot {
    serde_json::from_value(value).expect("a bot")
}

fn idle() -> Bot {
    bot(json!({"id": "prs", "state": "idle"}))
}

#[test]
fn a_bot_with_nothing_going_on_is_idle() {
    assert_eq!(idle().mood(Doing::default()), Mood::Idle);
}

#[test]
fn a_bot_answering_you_is_thinking() {
    assert_eq!(bot(json!({"id": "prs", "state": "thinking"})).mood(Doing::default()), Mood::Thinking);
}

#[test]
fn a_bot_running_a_routine_is_working() {
    assert_eq!(idle().mood(Doing { routine: true, ..Doing::default() }), Mood::Working);
}

#[test]
fn a_bot_asking_for_a_secret_is_waiting_for_you() {
    let asks = json!([{"id": 3, "names": ["token"], "about": "to read", "replace": false, "missing": ["token"]}]);
    assert_eq!(bot(json!({"id": "prs", "state": "idle", "asks": asks})).mood(Doing::default()), Mood::Waiting);
}

#[test]
fn a_bot_whose_turn_failed_shows_the_error() {
    assert_eq!(idle().mood(Doing { failed: true, ..Doing::default() }), Mood::Error);
}

#[test]
fn an_answer_you_have_not_read_is_a_success() {
    let last = json!({"kind": "bot", "text": "Done", "at": 1});
    let unread = bot(json!({"id": "prs", "state": "idle", "last": last, "unread": 1}));
    assert_eq!(unread.mood(Doing::default()), Mood::Success);
}

#[test]
fn an_answer_already_read_leaves_the_bot_idle() {
    let last = json!({"kind": "bot", "text": "Done", "at": 1});
    assert_eq!(bot(json!({"id": "prs", "state": "idle", "last": last})).mood(Doing::default()), Mood::Idle);
}

#[test]
fn a_bot_on_a_machine_that_is_down_is_offline_whatever_it_was_doing() {
    let thinking = bot(json!({"id": "prs", "state": "thinking"}));
    assert_eq!(thinking.mood(Doing { routine: true, failed: true, down: true }), Mood::Offline);
}

#[test]
fn an_error_line_marks_the_bot_failed_until_it_answers_again() {
    let mut bots = Bots::default();
    assert!(bots.turn_heard("prs", &Kind::Error));
    assert!(bots.failed("prs"));
    assert!(!bots.turn_heard("prs", &Kind::Step));
    assert!(bots.turn_heard("prs", &Kind::Bot));
    assert!(!bots.failed("prs"));
}

#[test]
fn a_new_message_from_you_clears_the_failure() {
    let mut bots = Bots::default();
    bots.turn_heard("prs", &Kind::Error);
    bots.turn_heard("prs", &Kind::You);
    assert!(!bots.failed("prs"));
}

#[test]
fn a_name_always_gets_the_same_look() {
    assert_eq!(look_at("prs", 11), look_at("prs", 11));
    assert_eq!(look_at(" PRs ", 11), look_at("prs", 11));
}

#[test]
fn names_spread_over_the_looks() {
    let names = ["prs", "notes", "ops", "news", "mail", "campus", "deploys", "inbox", "standup", "digest"];
    let looks: std::collections::HashSet<usize> = names.iter().map(|name| look_at(name, 11)).collect();
    assert!(looks.len() >= 6, "{looks:?}");
    assert!(looks.iter().all(|at| *at < 11));
}
