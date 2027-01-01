use super::*;
use crate::model::Tab;
use crate::model::machines::seen::ThereId;

fn aim() -> Aim {
    Aim { machine: "vps".into(), boot: "b".into(), workspace: ThereId::heard(7) }
}

fn labels(entries: &[Entry]) -> Vec<(String, bool)> {
    entries
        .iter()
        .map(|entry| match entry {
            Entry::Item { label, .. } | Entry::Submenu { label, .. } => (label.to_string(), true),
            Entry::Resting { label } | Entry::Heading(label) | Entry::Note(label) => (label.to_string(), false),
            Entry::Separator => (String::new(), false),
        })
        .collect()
}

fn notes(tabs: usize, closed: Option<usize>) -> ThereWorkspace {
    ThereWorkspace {
        name: "notes".into(),
        tabs: vec![Tab::default(); tabs],
        closed_agents: closed,
        ..ThereWorkspace::default()
    }
}

#[test]
fn closing_names_the_workspace_and_the_machine() {
    let (title, _) = close_question(&notes(1, None), "vps");
    assert_eq!(title, "Close the workspace notes on vps?");
}

#[test]
fn closing_says_what_stops() {
    let (_, one) = close_question(&notes(1, None), "vps");
    assert_eq!(one, "Its tab and the programs running in it stop. Its folder stays on disk there.");
    let (_, two) = close_question(&notes(2, None), "vps");
    assert_eq!(two, "Its 2 tabs and the programs running in them stop. Its folder stays on disk there.");
}

#[test]
fn closing_adds_the_closed_agents_the_snapshot_counts() {
    let (_, one) = close_question(&notes(0, Some(1)), "vps");
    assert_eq!(one, "Its folder stays on disk there. Its closed agent is forgotten.");
    let (_, two) = close_question(&notes(0, Some(3)), "vps");
    assert_eq!(two, "Its folder stays on disk there. Its 3 closed agents are forgotten.");
}

fn place() -> Option<MachinePlace> {
    let session: crate::model::Session =
        serde_json::from_str(crate::test_util::fixture!("machines/view.json")).expect("a view line");
    let seen = session.machine("vps")?;
    Some(MachinePlace::at(seen, seen.workspace(ThereId::heard(7))?, None))
}

#[test]
fn a_linked_machines_menu_offers_the_rename_and_the_ports() {
    let entries = there_entries(Ok(()), aim(), place());
    assert_eq!(labels(&entries), [(RENAME_WORKSPACE.to_string(), true), (PORTS.to_string(), true)]);
}

#[test]
fn a_machine_that_is_not_linked_says_why_and_rests_the_rename_but_still_offers_the_ports() {
    let entries = there_entries(Err("vps unreachable".to_string()), aim(), place());
    assert_eq!(
        labels(&entries),
        [("vps unreachable".to_string(), false), (RENAME_WORKSPACE.to_string(), false), (PORTS.to_string(), true)]
    );
}

fn pane_aim(collapse: bool) -> PaneAim {
    PaneAim { machine: "vps".into(), boot: "b".into(), pane: ThereId::heard(9), collapse }
}

#[test]
fn a_machines_agent_offers_only_its_fold() {
    assert_eq!(labels(&there_agent_entries(Ok(()), pane_aim(true))), [("Collapse".to_string(), true)]);
    assert_eq!(labels(&there_agent_entries(Ok(()), pane_aim(false))), [("Expand".to_string(), true)]);
}

#[test]
fn a_machine_out_of_reach_says_why_and_greys_the_fold() {
    let entries = there_agent_entries(Err("vps unreachable".into()), pane_aim(true));
    assert_eq!(labels(&entries), [("vps unreachable".to_string(), false), ("Collapse".to_string(), false)]);
}

#[test]
fn a_linked_loading_group_offers_each_role_tab_even_without_local_notices() {
    let line = crate::test_util::fixture!("flows/startup.jsonl").lines().nth(2).expect("starting");
    let mut session: crate::model::Session = serde_json::from_str(line).expect("linked server");
    let seen = &session.machines[0];
    let aim = PaneAim { machine: seen.name.clone(), boot: seen.boot.clone(), pane: ThereId::heard(7), collapse: true };
    let entries = labels(&member_tabs(&session, &aim));
    assert_eq!(entries.len(), 5);
    assert_eq!(entries[0], ("Show role1".to_string(), true));
    let saved = members(&session, &aim).remove(0);
    let place = saved.resolve(&session).expect("current tab");
    let ws = &mut session.machines[0].projects[0].workspaces[1];
    let tab = &mut ws.tabs[1];
    assert_eq!(place.tab, Some(tab.id));
    tab.id = ThereId::heard(401);
    assert_eq!(saved.resolve(&session).expect("moved").tab, Some(ThereId::heard(401)));
    let original = session.machines[0].projects[0].workspaces[1].tabs[1].panes[0].role.take();
    assert!(saved.resolve(&session).is_err());
    session.machines[0].projects[0].workspaces[1].tabs[1].panes[0].role = original;
    let tab = session.machines[0].projects[0].workspaces[1].tabs.remove(1);
    assert!(saved.resolve(&session).is_err());
    session.machines[0].projects[0].workspaces[1].tabs.push(tab);
    session.machines[0].boot = "another".into();
    assert!(saved.resolve(&session).is_err());
    assert!(member_tabs(&session, &aim).is_empty());
}

#[test]
fn an_expanded_linked_group_keeps_the_exited_roles_shell_available_from_agents() {
    let line = crate::test_util::fixture!("flows/startup.jsonl").lines().nth(2).expect("startup");
    let mut session: crate::model::Session = serde_json::from_str(line).expect("linked server");
    let ws = &mut session.machines[0].projects[0].workspaces[1];
    ws.tabs[0].panes[0].collapsed = false;
    let shell = &mut ws.tabs[2].panes[0];
    shell.agent = None;
    shell.status = None;
    ws.run.as_mut().expect("run").exited.push("role2".into());
    let mut flows = crate::model::agent_flows::AgentFlows::default();
    flows.reconcile(&session);
    let seen = &session.machines[0];
    let key = crate::model::PaneKey::there(seen, ThereId::heard(7));
    assert!(flows.expand(&key));
    let rows = session.section_agents(&session.project_order(), |_| false, &flows);
    let lead = rows.iter().find(|r| crate::model::PaneKey::from(*r) == key).expect("lead");
    let crate::model::SectionRow::There(row) = lead else { panic!("linked") };
    assert!(flows.summary(&key).is_none());
    assert_eq!(flows.details(&key, "shell".into()), "Flow needs attention · role2 exited · shell");
    assert_eq!(flows.status(&key, None), None);
    let aim = row.fold_aim();
    assert!(flows.show_members(&key));
    assert!(labels(&member_tabs(&session, &aim)).contains(&("Show role2".into(), true)));
    let menu = members(&session, &aim);
    let role = menu.iter().find(|m| m.role == "role2").expect("shell");
    assert_eq!(role.resolve(&session).expect("live tab").tab, Some(row.agent.workspace.tabs[2].id));
}
