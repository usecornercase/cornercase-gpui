use super::*;
use crate::model::ThereId;
use crate::sidebar::Target;

fn strs(words: &[&str]) -> Vec<String> {
    words.iter().map(ToString::to_string).collect()
}

fn bot(id: &str) -> Bot {
    Bot { id: id.into(), name: id.into(), ..Bot::default() }
}

#[test]
fn a_bots_rename_sends_its_new_name_trimmed() {
    let sent = renamed(Renaming::Bot("prs".into()), "PRs", " PR reviews ");
    assert_eq!(sent, Some(Renamed::Bot("prs".into(), "PR reviews".into())));
}

#[test]
fn an_empty_blank_or_unchanged_bot_name_sends_nothing() {
    for text in ["", "   ", "PRs"] {
        assert_eq!(renamed(Renaming::Bot("prs".into()), "PRs", text), None, "{text:?}");
    }
}

#[test]
fn the_other_rows_rename_as_before() {
    let here = |target, text: &str| renamed(Renaming::Here(target), "old", text);
    assert_eq!(here(Target::Group(3), ""), None);
    assert_eq!(here(Target::Group(3), "Ops"), Some(Renamed::Args(strs(&["rename", "--group", "3", "Ops"]))));
    assert_eq!(here(Target::Project(1), ""), Some(Renamed::Args(strs(&["rename", "--project", "1", ""]))));
    assert_eq!(here(Target::Workspace(2), "x"), Some(Renamed::Args(strs(&["rename", "--workspace", "2", "x"]))));
    assert_eq!(here(Target::Tab(4), "x"), Some(Renamed::Args(strs(&["rename", "--tab", "4", "x"]))));
    let aim = Aim { machine: "m".into(), boot: "b".into(), workspace: ThereId::default() };
    let there = renamed(Renaming::There(aim.clone()), "old", " x ");
    assert_eq!(there, Some(Renamed::There(aim, "x".into())));
}

#[test]
fn a_bots_rename_field_reads_bot_name_and_the_others_keep_theirs() {
    assert_eq!(rename_placeholder(&Renaming::Bot("prs".into())), "bot name");
    assert_eq!(rename_placeholder(&Renaming::Here(Target::Group(1))), "group name");
}

#[test]
fn a_bots_rename_is_gone_once_the_list_drops_the_bot() {
    let what = Renaming::Bot("prs".into());
    assert!(rename_gone(&what, &[bot("ops")]));
    assert!(!rename_gone(&what, &[bot("ops"), bot("prs")]));
    assert!(!rename_gone(&Renaming::Here(Target::Tab(1)), &[]));
}

#[test]
fn a_rename_ended_by_its_bot_leaving_takes_the_keys_only_if_its_field_had_them() {
    assert_eq!(gone_end(true, true), GoneEnd::GiveKeysBack);
    assert_eq!(gone_end(true, false), GoneEnd::DropOnly);
    assert_eq!(gone_end(false, true), GoneEnd::Leave);
    assert_eq!(gone_end(false, false), GoneEnd::Leave);
}

#[test]
fn confirming_the_automatic_value_makes_a_local_name_and_blank_resets_it() {
    let edit = super::super::agents::AgentEdit::sample();
    let what = Renaming::Agent(edit.clone());
    let saved = |text| renamed(what.clone(), "Current", text);
    assert_eq!(saved("Current"), Some(Renamed::Agent(edit.clone(), "Current".into())));
    assert_eq!(saved("  🪴 日本語  "), Some(Renamed::Agent(edit.clone(), "🪴 日本語".into())));
    assert_eq!(saved("  "), Some(Renamed::Agent(edit, String::new())));
}

#[test]
fn changing_an_agent_label_does_not_send_a_tab_rename() {
    let edit = super::super::agents::AgentEdit::sample();
    let draft = Renaming::Agent(edit.clone());
    let saved = renamed(draft, "First", "  日本語 🐾  ");
    assert_eq!(saved, Some(Renamed::Agent(edit, "日本語 🐾".into())));
}

#[test]
fn a_blur_discards_the_draft_and_a_late_submit_cannot_undo_a_reset_or_end_the_next_edit() {
    let mut names = super::super::agents::Personal::default();
    let line = crate::test_util::fixture!("flows/startup.jsonl").lines().nth(9).expect("live");
    names.reconcile(&serde_json::from_str(line).expect("session"));
    let key = crate::model::PaneKey::Here(8);
    let edit = names.edit(key.clone(), "section-agent");
    names.rename(&edit, "Pinned");
    let title = |names: &super::super::agents::Personal| names.title(&key, || "Now automatic".into()).to_string();
    assert_eq!(title(&names), "Pinned");
    let draft = |field| Rename { what: Renaming::Agent(edit.clone()), field, initial: "Pinned".into(), _blur: None };
    let mut active = Some(draft(41));
    let old = |field: &u64| *field == 41;
    let text = |_: &u64| "Discard me".to_owned();
    assert_eq!(finish_draft(&mut active, old, EndEdit::Blur, text), Some((None, false)));
    assert!(active.is_none());
    names.rename(&edit, "");
    assert_eq!(finish_draft(&mut active, old, EndEdit::Submit, text), None);
    assert_eq!(title(&names), "Now automatic");
}

#[test]
fn the_previous_fields_blur_and_submit_leave_the_new_draft_and_its_focus_alone() {
    let edit = super::super::agents::AgentEdit::sample();
    let mut active =
        Some(Rename { what: Renaming::Agent(edit.clone()), field: 42, initial: "Auto".into(), _blur: None });
    let old = |field: &u64| *field == 41;
    let text = |_: &u64| "Discard me".to_owned();
    assert_eq!(finish_draft(&mut active, old, EndEdit::Blur, text), None);
    assert_eq!(finish_draft(&mut active, old, EndEdit::Submit, text), None);
    assert_eq!(active.as_ref().map(|r| r.field), Some(42));
    let sent = finish_draft(&mut active, |id| *id == 42, EndEdit::Submit, |_| "New".into());
    assert_eq!(sent, Some((Some(Renamed::Agent(edit, "New".into())), true)));
    assert!(active.is_none());
}
