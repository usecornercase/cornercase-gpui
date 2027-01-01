use super::*;
use crate::model::ThereId;

fn session() -> Session {
    serde_json::from_str(r#"{"boot":"one","projects":[{"workspaces":[{"tabs":[{"panes":[{"id":1,"agent":"a","conversation":"abc"}]}]}]}],"machines":[{"name":"lab","boot":"two","projects":[{"workspaces":[{"tabs":[{"panes":[{"id":1,"agent":"b"}]}]}]}]}]}"#).expect("two machines")
}

fn named(state: &Personal, key: &PaneKey) -> String {
    state.title(key, || "latest".into()).to_string()
}

#[test]
fn the_two_names_and_colours_reset_independently_across_servers() {
    let mut state = Personal::default();
    let mut session = session();
    state.reconcile(&session);
    let there = PaneKey::there(&session.machines[0], ThereId::heard(1));
    let local = state.edit(PaneKey::Here(1), "agent");
    let remote = state.edit(there.clone(), "section-agent");
    state.rename(&local, "  日本語 🐾  ");
    state.rename(&remote, "remote");
    state.change(&local, |s| s.colour = Some(5));
    state.change(&remote, |s| s.colour = Some(2));
    session.projects[0].workspaces[0].tabs[0].panes[0].conversation = None;
    state.reconcile(&session);
    assert_eq!(named(&state, &local.key), "日本語 🐾");
    assert_eq!(named(&state, &there), "remote");
    state.rename(&local, " ");
    state.change(&remote, |s| s.colour = None);
    assert_eq!(named(&state, &local.key), "latest");
    assert_eq!(state.colour(&local.key), Some(5));
    assert_eq!(state.colour(&there), None);
    assert_eq!(named(&state, &there), "remote");
    state.rename(&remote, "");
    assert!(!state.styles.contains_key(&there));
}

#[test]
fn reusing_a_pane_drops_old_styles_and_pending_actions() {
    let mut state = Personal::default();
    let mut session = session();
    state.reconcile(&session);
    let local = state.edit(PaneKey::Here(1), "agent");
    state.rename(&local, "first");
    let there = state.edit(PaneKey::there(&session.machines[0], ThereId::heard(1)), "section-agent");
    state.rename(&there, "remote");
    session.machines[0].boot = "three".into();
    let pane = &mut session.projects[0].workspaces[0].tabs[0].panes[0];
    pane.conversation = Some("def".into());
    state.reconcile(&session);
    state.rename(&local, "late");
    assert!(state.styles.is_empty());
    assert!(!state.current(&there));
    let next = state.edit(local.key, "agent");
    session.boot = "other".into();
    state.reconcile(&session);
    assert!(!state.current(&next));
}

#[test]
fn a_draft_on_a_row_belongs_to_no_other_copy_of_the_row() {
    let mut state = Personal::default();
    let mut s = session();
    state.reconcile(&s);
    let key = PaneKey::Here(1);
    let draft = state.edit(key.clone(), "agent");
    assert_ne!(draft, state.edit(key.clone(), "section-agent"));
    let initial = named(&state, &key);
    s.projects[0].workspaces[0].tabs[0].panes[0].title = Some("Changed".into());
    state.reconcile(&s);
    assert_eq!(draft, state.edit(key.clone(), "agent"));
    assert!(state.styles.is_empty());
    state.rename(&draft, &initial);
    assert_eq!(state.title(&key, || "Changed".into()).as_ref(), "latest");
    state.rename(&draft, "");
    assert_eq!(state.title(&key, || "Changed".into()).as_ref(), "Changed");
}

#[test]
fn a_departed_pane_takes_its_alias_and_colour_with_it() {
    let mut state = Personal::default();
    let mut s = session();
    state.reconcile(&s);
    let old = state.edit(PaneKey::Here(1), "agent");
    state.rename(&old, "One");
    state.change(&old, |style| style.colour = Some(3));
    let before = state.revision();
    s.projects.clear();
    state.reconcile(&s);
    assert!(state.revision() > before);
    assert!(state.styles.is_empty());
    state.reconcile(&session());
    state.rename(&old, "Late");
    assert!(!state.current(&old));
    assert_eq!(named(&state, &old.key), "latest");
}

#[test]
fn gpui_builds_coloured_agent_rows_with_a_single_hover_style() {
    let mut state = Personal::default();
    state.reconcile(&session());
    let linked = session();
    let there = PaneKey::there(&linked.machines[0], ThereId::heard(1));
    let spots = ui::orbits::Spots::default();
    for key in [PaneKey::Here(1), there] {
        let edit = state.edit(key, "agent");
        for colour in [Some(1), Some(5), None] {
            state.set_colour(&edit, colour);
            for selected in [true, false] {
                let badge = state.badge(&edit.key, selected, Some("done"), true).draw(&spots);
                let _row = state.row(&edit.key, "agent".into(), selected).child(badge);
            }
        }
    }
}

#[test]
fn removing_the_row_tint_restores_the_original_status_ink_on_both_badges() {
    let mut names = Personal::default();
    names.reconcile(&session());
    let edit = names.edit(PaneKey::Here(1), "agent");
    let rose = theme::current::preset("rose-pine").expect("rose pine");
    let done = rose.chrome.done;
    names.set_colour(&edit, Some(5));
    let selected = names.badge(&edit.key, true, Some("done"), false);
    assert_eq!(selected.status, Some("done"));
    assert_eq!(selected.slot, Some(5));
    assert!(selected.selected);
    assert!(!selected.animate);
    assert_ne!(selected.ink(&rose, done), done);
    names.set_colour(&edit, None);
    assert_eq!(names.badge(&edit.key, true, Some("done"), false).ink(&rose, done), done);
}
