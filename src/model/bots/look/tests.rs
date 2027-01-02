use super::*;
use crate::cli::Version;

#[test]
fn a_bot_takes_the_look_its_id_gives_as_the_terminal_does() {
    let cases = [
        ("prs", "heart"),
        ("notes", "honey"),
        ("ops", "cat"),
        ("weekly", "star"),
        (" Weekly ", "star"),
        ("releases", "cherry"),
        ("news", "mint"),
    ];
    for (id, look) in cases {
        assert_eq!(LOOKS[look_at(id)], look, "{id}");
    }
}

#[test]
fn a_bot_draws_the_look_cornercase_reports() {
    let bot = Bot { id: "prs".into(), look: "ghost".into(), ..Bot::default() };
    assert_eq!(bot.look_in_use(), 2);
}

#[test]
fn a_bot_without_a_reported_look_draws_the_one_its_id_gives() {
    let bot = Bot { id: "prs".into(), ..Bot::default() };
    assert_eq!(bot.look_in_use(), look_at("prs"));
    let unknown = Bot { look: "dragon".into(), ..bot };
    assert_eq!(unknown.look_in_use(), look_at("prs"));
}

#[test]
fn a_pick_starts_from_the_look_it_was_given() {
    assert_eq!(Pick::of(Some("cobalt")), Pick::Look(7));
    assert_eq!(Pick::of(Some("dragon")), Pick::Default);
    assert_eq!(Pick::of(None), Pick::Default);
}

#[test]
fn the_default_pick_draws_the_look_of_the_id() {
    assert_eq!(Pick::Default.drawn("ops"), look_at("ops"));
    assert_eq!(Pick::Look(8).drawn("ops"), 8);
}

#[test]
fn a_new_bot_sends_only_a_chosen_look() {
    assert_eq!(Pick::Default.sent(&LookRow::Picks), None);
    assert_eq!(Pick::Look(2).sent(&LookRow::Picks).as_deref(), Some("ghost"));
    assert_eq!(Pick::Look(2).sent(&LookRow::Lacks(String::new())), None);
}

#[test]
fn an_edit_can_send_default_to_go_back_to_the_ids_look() {
    assert_eq!(Pick::Default.resent(&LookRow::Picks).as_deref(), Some(DEFAULT_LOOK));
    assert_eq!(Pick::Look(0).resent(&LookRow::Picks).as_deref(), Some("star"));
    assert_eq!(Pick::Default.resent(&LookRow::Lacks(String::new())), None);
}

#[test]
fn an_older_server_says_which_release_chooses_a_look() {
    let old = Version::new(0, 14, 41);
    let LookRow::Lacks(words) = look_row(Some(Lacks::Server(Some(old))), Os::Mac) else { panic!("lacks") };
    assert!(words.contains("0.14.42"), "{words}");
    assert!(words.contains("0.14.41"), "{words}");
    assert_eq!(look_row(None, Os::Mac), LookRow::Picks);
}

#[test]
fn only_the_eleven_names_are_known_looks() {
    assert_eq!(known_look(" mint ").as_deref(), Some("mint"));
    assert_eq!(known_look("default"), None);
    assert_eq!(known_look(""), None);
}
