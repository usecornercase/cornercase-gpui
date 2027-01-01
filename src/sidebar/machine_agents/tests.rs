use super::*;
use crate::model::machines::LinkState;
use crate::model::{SectionRow, Session};
use crate::panels::flows::model::epoch;
use crate::test_util::fixture;

const SEEN: &str = "2026-11-06T01:23:55.000Z";

fn session() -> Session {
    serde_json::from_str(fixture!("machines/agents_status.json")).expect("parses")
}

fn first_there<'a>(rows: &'a [SectionRow<'a>]) -> &'a ThereRow<'a> {
    rows.iter()
        .find_map(|row| match row {
            SectionRow::There(row) => Some(row),
            SectionRow::Here(_) => None,
        })
        .expect("a row on the machine")
}

fn line(session: &Session, now: i64) -> String {
    let rows =
        session.section_agents(&session.project_order(), |_| false, &crate::model::agent_flows::AgentFlows::default());
    let row = first_there(&rows);
    there_line(row, Some(session.there_place(&row.agent)), &Look::default(), now)
}

fn fell(session: &mut Session) -> i64 {
    session.machines[0].state = LinkState::Unreachable;
    session.machines[0].seen = Some(SEEN.into());
    epoch(SEEN).expect("a time") + 120
}

#[test]
fn a_row_names_its_place_then_what_the_agent_is() {
    assert_eq!(line(&session(), 0), "shop › main · claude");
}

#[test]
fn a_machine_that_fell_says_when_it_was_last_seen_instead_of_the_details() {
    let mut session = session();
    let now = fell(&mut session);
    assert_eq!(line(&session, now), "shop › main · idle · seen 2 min ago");
}

#[test]
fn a_machine_that_fell_says_the_status_it_last_heard() {
    let mut session = session();
    let now = fell(&mut session);
    let panes = session.machines[0].projects.iter_mut().flat_map(|p| &mut p.workspaces).flat_map(|w| &mut w.tabs);
    panes.flat_map(|tab| &mut tab.panes).for_each(|pane| pane.status = Some("waiting".into()));
    assert_eq!(line(&session, now), "shop › main · waiting · seen 2 min ago");
}

#[test]
fn the_row_is_another_element_once_the_machine_restarted() {
    let mut session = session();
    let before = {
        let rows = session.section_agents(
            &session.project_order(),
            |_| false,
            &crate::model::agent_flows::AgentFlows::default(),
        );
        row_id(first_there(&rows))
    };
    session.machines[0].boot = "later".into();
    let rows =
        session.section_agents(&session.project_order(), |_| false, &crate::model::agent_flows::AgentFlows::default());
    assert_ne!(before, row_id(first_there(&rows)));
}

#[test]
fn a_wide_row_keeps_all_three_tags() {
    let fit = fit_tags(234., true, 3, "vps");
    assert_eq!(fit, Fit { attention: true, hidden: true, machine: true });
}

#[test]
fn a_row_with_nothing_folded_has_only_the_machine() {
    let fit = fit_tags(234., false, 0, "vps");
    assert_eq!(fit, Fit { attention: false, hidden: false, machine: true });
}

#[test]
fn a_narrower_row_drops_the_count_first() {
    let fit = fit_tags(116., true, 3, "vps");
    assert_eq!(fit, Fit { attention: true, hidden: false, machine: true });
}

#[test]
fn the_count_never_outlasts_the_machine_though_it_is_smaller() {
    let fit = fit_tags(112., true, 3, "vps");
    assert_eq!(fit, Fit { attention: true, hidden: false, machine: false });
}

#[test]
fn narrower_still_it_drops_the_machine_and_the_waiting_agent_stays() {
    let fit = fit_tags(90., true, 3, "vps");
    assert_eq!(fit, Fit { attention: true, hidden: false, machine: false });
}

#[test]
fn a_row_with_no_room_says_nothing_rather_than_running_over_the_place() {
    let fit = fit_tags(66., true, 3, "vps");
    assert!(!fit.any());
}

#[test]
fn a_long_machine_name_needs_no_more_room_than_a_short_one_since_it_is_cut() {
    assert_eq!(fit_tags(234., true, 3, "a-very-long-machine-name"), fit_tags(234., true, 3, "lab"));
}

fn tag() -> HereTag {
    HereTag { icon: crate::model::machines::MachineIcon::Laptop, name: "mac".into() }
}

#[test]
fn a_local_row_without_this_computer_s_tag_keeps_its_count_as_before() {
    assert_eq!(local_figures(None, 100., 0, 3), (true, false));
    assert_eq!(local_figures(None, 100., 0, 0), (false, false));
}

#[test]
fn a_wide_local_row_shows_its_count_and_this_computer_s_tag() {
    assert_eq!(local_figures(Some(&tag()), 360., 0, 3), (true, true));
}

#[test]
fn a_local_row_with_nothing_folded_has_only_the_tag() {
    assert_eq!(local_figures(Some(&tag()), 360., 0, 0), (false, true));
}

#[test]
fn a_narrower_local_row_drops_the_count_before_the_tag() {
    assert_eq!(local_figures(Some(&tag()), 122., 0, 3), (false, true));
}

#[test]
fn a_deeper_local_row_has_less_room_for_the_tag() {
    assert_eq!(local_figures(Some(&tag()), 122., 3, 3), (false, false));
}

#[test]
fn a_hovered_local_row_keeps_half_of_its_width_for_the_text() {
    let row = 200. - EDGES;
    assert_eq!(hover_cap(200., 0, 2) + room(2), row / 2.);
    assert!(hover_cap(200., 0, 2) > 0.);
}

#[test]
fn a_hovered_local_row_with_no_room_gives_the_buttons_everything() {
    assert_eq!(hover_cap(60., 0, 2), 0.);
    assert!(hover_cap(256., 0, 2) > hover_cap(200., 0, 2));
    assert!(hover_cap(256., 3, 2) < hover_cap(256., 0, 2));
}

#[test]
fn a_linked_leaf_has_room_for_its_menu_but_no_fold_action() {
    let ws = session();
    let rows = ws.section_agents(&ws.project_order(), |_| false, &crate::model::agent_flows::AgentFlows::default());
    let leaf = rows
        .iter()
        .find_map(|row| match row {
            SectionRow::There(team) if team.children == 0 => Some(team),
            _ => None,
        })
        .expect("leaf");
    assert!(!parent_menu(leaf.children));
    let width = 168.;
    let fit = end_fit(width, leaf.depth, false, 0, "a-long-host");
    let end = linked_end(fit);
    assert_eq!(end.buttons, 1);
    let remaining = width - EDGES - indent(leaf.depth) - room(end.buttons) - hover_cap(width, leaf.depth, end.buttons);
    assert!(remaining >= ROW_SIDES + LEAD + MIN_PLACE);
}

fn folded_group(state: &str) -> Session {
    let line = fixture!("flows/startup.jsonl").lines().nth(9).expect("ready");
    let mut s: Session = serde_json::from_str(line).expect("session");
    let ws = &mut s.machines[0].projects[0].workspaces[1];
    ws.tabs[0].panes[0].collapsed = true;
    for tab in &mut ws.tabs {
        tab.panes[0].status = Some("working".into());
    }
    let mut child = ws.tabs[1].panes[0].clone();
    child.parent = Some(child.id);
    child.id = crate::model::ThereId::heard(400);
    child.role = None;
    child.status = Some(state.into());
    ws.tabs[1].panes.push(child);
    s
}

#[test]
fn a_folded_teams_hidden_non_role_alert_survives_the_summary() {
    let s = folded_group("waiting");
    let mut flows = crate::model::agent_flows::AgentFlows::default();
    flows.reconcile(&s);
    let rows = s.section_agents(&s.project_order(), |_| false, &flows);
    let row = first_there(&rows);
    let key = crate::model::PaneKey::there(row.agent.seen, row.agent.pane.id);
    let main = flows.status(&key, row.agent.pane.status.as_deref());
    assert_eq!(main, Some("working"));
    assert_eq!(hidden_alert(row, &flows), Some("waiting"));
    assert_eq!(team_place(row, flows.summary(&key).and_then(|t| t.waiting.as_ref())), row.agent.place());
}

#[test]
fn the_trailing_done_badge_uses_the_folded_leaders_selection_and_colour() {
    let s = folded_group("done");
    let mut flows = crate::model::agent_flows::AgentFlows::default();
    flows.reconcile(&s);
    let rows = s.section_agents(&s.project_order(), |_| false, &flows);
    let row = first_there(&rows);
    let key = crate::model::PaneKey::there(row.agent.seen, crate::model::ThereId::heard(7));
    let mut personal = super::super::agents::Personal::default();
    personal.reconcile(&s);
    let edit = personal.edit(key, "section-agent");
    let preset = crate::theme::current::preset("rose-pine").expect("rose-pine");
    let done = preset.chrome.done;
    let ordinary = trailing_badge(row, &flows, &personal, true).expect("default");
    assert_eq!(ordinary.ink(&preset, done), done);
    personal.set_colour(&edit, Some(5));
    let selected = trailing_badge(row, &flows, &personal, true).expect("folded Done");
    assert_eq!(selected.status, Some("done"));
    assert_eq!(selected.slot, Some(5));
    assert!(selected.selected);
    assert_eq!(selected.animate, row.agent.seen.linked());
    assert_eq!(selected.ink(&preset, done), crate::theme::colour::agent_ink(&preset, done, Some(5), true));
    assert_ne!(selected.ink(&preset, done), done);
    let unselected = trailing_badge(row, &flows, &personal, false).expect("unselected");
    assert!(!unselected.selected);
    assert_eq!(unselected.slot, Some(5));
    let _frame = selected.draw(&ui::orbits::Spots::default());
}

#[test]
fn the_trailing_alert_is_absent_when_the_main_badge_already_shows_the_wait() {
    let mut s = folded_group("waiting");
    s.machines[0].projects[0].workspaces[1].tabs[1].panes[0].status = Some("waiting".into());
    let mut flows = crate::model::agent_flows::AgentFlows::default();
    flows.reconcile(&s);
    let rows = s.section_agents(&s.project_order(), |_| false, &flows);
    let personal = super::super::agents::Personal::default();
    let row = first_there(&rows);
    assert_eq!(row.attention(), Some("waiting"));
    assert!(trailing_badge(row, &flows, &personal, true).is_none());
}
