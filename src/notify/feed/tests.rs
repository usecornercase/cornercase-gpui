use super::*;

fn fixture(name: &str) -> Event {
    let text = match name {
        "notice" => crate::test_util::fixture!("events/notice.json"),
        "notice-sound" => crate::test_util::fixture!("events/notice-sound.json"),
        "notice-machine" => crate::test_util::fixture!("events/notice-machine.json"),
        "clipboard" => crate::test_util::fixture!("events/clipboard.json"),
        "message" => crate::test_util::fixture!("events/message.json"),
        "message-workspace" => crate::test_util::fixture!("events/message-workspace.json"),
        "message-failed" => crate::test_util::fixture!("events/message-failed.json"),
        "bell" => crate::test_util::fixture!("events/bell.json"),
        "status" => crate::test_util::fixture!("events/status.json"),
        "dropped" => crate::test_util::fixture!("events/dropped.json"),
        "opened" => crate::test_util::fixture!("events/opened-accounts.json"),
        _ => unreachable!(),
    };
    parse_event(text).expect("a fixture parses")
}

#[test]
fn reads_a_notice() {
    let Event::Notice(n) = fixture("notice") else { panic!("not a notice") };
    assert_eq!(n.token, "cc-ab12cd-3");
    assert_eq!(n.message, "claude needs you in shop › default");
    assert_eq!(n.panes, [4]);
    assert_eq!(n.sound, None);
    assert_eq!(n.toast_kind(), ToastKind::NeedsYou);
    assert_eq!(n.headline(), "claude needs you");
}

#[test]
fn a_notice_of_ours_goes_by_its_token() {
    let Event::Notice(n) = fixture("notice") else { panic!("not a notice") };
    assert_eq!(n.machine, None);
    assert_eq!(n.there(&[]), None);
    assert_eq!(n.go(None), ToastGo::Run(args(&["go", "cc-ab12cd-3"])));
}

#[test]
fn reads_a_notice_of_an_agent_on_a_machine() {
    let Event::Notice(n) = fixture("notice-machine") else { panic!("not a notice") };
    assert_eq!(n.machine.as_deref(), Some("vps"));
    assert_eq!(n.message, "claude on vps needs you in shop › notes");
    assert_eq!(n.sound.as_deref(), Some("needs-you"));
    assert_eq!(n.toast_kind(), ToastKind::NeedsYou);
    assert_eq!(n.headline(), "claude needs you");
}

#[test]
fn a_notice_of_an_agent_on_a_machine_goes_to_its_panes_there_not_by_its_token() {
    let Event::Notice(n) = fixture("notice-machine") else { panic!("not a notice") };
    let seen = MachineSeen { name: "vps".into(), boot: "b".into(), ..MachineSeen::default() };
    let there = NoticeThere {
        machine: "vps".into(),
        boot: "b".into(),
        panes: vec![ThereId::heard(15)],
        gone: "claude in shop › notes is gone".into(),
    };
    assert_eq!(n.there(&[seen]).as_ref(), Some(&there));
    assert_eq!(n.go(Some(there.clone())), ToastGo::Machine(there));
}

#[test]
fn reads_a_notice_with_its_sound() {
    let Event::Notice(n) = fixture("notice-sound") else { panic!("not a notice") };
    assert_eq!(n.sound.as_deref(), Some("finished"));
    assert_eq!(n.toast_kind(), ToastKind::Done);
    assert_eq!(n.headline(), "claude finished");
}

#[test]
fn reads_host_events() {
    assert_eq!(fixture("clipboard"), Event::Clipboard { text: "hello\nworld".into(), pane: Some(4) });
    assert_eq!(fixture("bell"), Event::Bell { count: 3, tab: Some(3), pane: Some(4) });
}

#[test]
fn other_events_are_skipped() {
    assert_eq!(fixture("status"), Event::Other);
    assert_eq!(fixture("dropped"), Event::Other);
    assert_eq!(fixture("opened"), Event::Other);
    assert_eq!(parse_event(r#"{"event":"something-new","x":1}"#), Some(Event::Other));
    assert_eq!(parse_event("pane 5  claude  working → waiting"), None);
}

#[test]
fn reads_a_message_from_outside_any_pane() {
    let Event::Message(m) = fixture("message") else { panic!("not a message") };
    assert_eq!(m.kind, "notify");
    assert_eq!(m.text, "the release build is ready");
    assert_eq!(m.panes, Vec::<u64>::new());
    assert_eq!(m.workspace, None);
}

#[test]
fn reads_a_message_about_a_workspace() {
    let Event::Message(m) = fixture("message-workspace") else { panic!("not a message") };
    assert_eq!(m.kind, "flow-merged");
    assert_eq!(m.text, "pull request merged in fix-login: 2 agents closed · ▶ on the workspace reopens them");
    assert_eq!(m.panes, [4, 5]);
    assert_eq!(m.workspace, Some(2));
}

#[test]
fn a_message_of_a_kind_this_window_does_not_know_is_read() {
    let line = r#"{"event":"message","kind":"tunnel-something","message":"x","panes":[]}"#;
    assert!(matches!(parse_event(line), Some(Event::Message(m)) if m.kind == "tunnel-something"));
}

#[test]
fn a_message_with_fields_of_a_newer_server_is_read() {
    let line = r#"{"event":"message","kind":"notify","message":"x","entry":4,"severity":"high","project":1}"#;
    assert!(matches!(parse_event(line), Some(Event::Message(_))));
}

#[test]
fn a_message_without_text_is_skipped_and_the_next_line_still_reads() {
    assert_eq!(parse_event(r#"{"event":"message","kind":"notify"}"#), None);
    assert!(matches!(fixture("message"), Event::Message(_)));
}

fn snapshot() -> AppState {
    let value: Value = serde_json::from_str(crate::test_util::fixture!("app/snapshot.json")).expect("fixture");
    AppState::from_value(&value)
}

#[test]
fn reads_the_app_state() {
    let app = snapshot();
    assert_eq!(app.revision, 4);
    assert_eq!(app.boot.as_deref(), Some("4242-1760600000"));
    let release = app.release().expect("a release");
    assert_eq!(release.version, "9.0.0");
    assert_eq!(release.notes.len(), 2);
    assert_eq!(release.notes[1].text, "- Skipped one.");
    let update = app.update.as_ref().expect("update");
    assert_eq!(update.install.as_ref().map(|i| i.method.as_str()), Some("replace"));
    assert!(!update.installed);
}

#[test]
fn reads_away_and_keep_awake_from_the_app_state() {
    let app = snapshot();
    assert!(app.away_ready());
    assert_eq!(app.away_on(), ["telegram"]);
    let awake = app.keep_awake.as_ref().expect("keep awake");
    assert!(awake.held);
    assert_eq!(awake.by.as_deref(), Some("caffeinate"));
}

#[test]
fn reads_an_app_state_without_an_update() {
    let value = serde_json::json!({
        "away": [{"away": false, "platform": "telegram", "ready": false}],
        "keep_awake": null,
        "update": {"checked": "2026-10-23T17:35:31.598Z", "checking": false, "error": null,
            "install": {"command": "brew update && brew upgrade cornercase", "method": "command"},
            "install_error": null, "installed": false, "installing": false, "none": "up-to-date",
            "release": null},
        "version": "0.12.189"
    });
    let app = AppState::from_value(&value);
    assert!(app.release().is_none());
    assert!(!app.away_ready());
    assert!(app.keep_awake.is_none());
    let install = app.update.and_then(|u| u.install).expect("install");
    assert_eq!(install.command.as_deref(), Some("brew update && brew upgrade cornercase"));
}

#[test]
fn reads_the_prefs() {
    let config = serde_json::json!({"settings": [
        {"key": "desktop_notifications", "value": "off"},
        {"key": "sound", "value": true},
        {"key": "sound_waiting", "value": "~/ding.wav"},
        {"key": "sound_done", "value": ""},
    ]});
    let prefs = Prefs::from_config(&config);
    assert!(!prefs.desktop);
    assert_eq!(prefs.sound_waiting, "~/ding.wav");
    assert!(Prefs::from_config(&serde_json::json!({})).desktop);
}

#[test]
fn a_sound_file_that_is_not_there_plays_the_system_sound() {
    let prefs = Prefs { sound_waiting: "~/ding.wav".into(), ..Prefs::default() };
    for os in [Os::Mac, Os::Linux, Os::Windows] {
        assert_eq!(prefs.own_sound(os, "needs-you", "/nowhere"), None);
        assert_eq!(prefs.own_sound(os, "finished", "/nowhere"), None);
    }
}

#[test]
fn plays_the_users_own_file() {
    let dir = std::env::temp_dir().join(format!("cornercase-gpui-sound-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    std::fs::write(dir.join("ding.wav"), b"RIFF").expect("file");
    let prefs = Prefs { sound_waiting: "~/ding.wav".into(), ..Prefs::default() };
    let home = dir.to_string_lossy().to_string();
    let played = prefs.own_sound(Os::CURRENT, "needs-you", &home).expect("the file is there");
    assert_eq!(Path::new(&played), dir.join("ding.wav"));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_relative_sound_path_plays_the_system_sound() {
    let prefs = Prefs { sound_waiting: "ding.wav".into(), ..Prefs::default() };
    assert_eq!(prefs.own_sound(Os::CURRENT, "needs-you", "/tmp"), None);
    assert_eq!(sound_path(Os::Windows, "ding.wav", r"C:\Users\me"), None);
}

#[test]
fn on_unix_a_sound_file_of_your_own_is_absolute_or_in_your_home() {
    assert_eq!(sound_path(Os::Linux, "~/s/ding.wav", "/home/me").as_deref(), Some("/home/me/s/ding.wav"));
    assert_eq!(sound_path(Os::Mac, "/s/ding.aiff", "/Users/me").as_deref(), Some("/s/ding.aiff"));
    assert_eq!(sound_path(Os::Linux, "~/ding.wav", ""), None);
    assert_eq!(sound_path(Os::Mac, r"C:\ding.wav", "/Users/me"), None);
}

#[test]
fn on_windows_a_sound_file_of_your_own_is_on_a_drive_or_in_your_home() {
    let home = r"C:\Users\me";
    assert_eq!(sound_path(Os::Windows, "~/Music/ding.wav", home).as_deref(), Some(r"C:\Users\me\Music\ding.wav"));
    assert_eq!(sound_path(Os::Windows, r"~\ding.wav", home).as_deref(), Some(r"C:\Users\me\ding.wav"));
    assert_eq!(sound_path(Os::Windows, r"D:\sounds\ding.wav", home).as_deref(), Some(r"D:\sounds\ding.wav"));
    assert_eq!(sound_path(Os::Windows, "d:/ding.wav", home).as_deref(), Some("d:/ding.wav"));
    assert_eq!(sound_path(Os::Windows, r"\\server\share\ding.wav", home), None);
    assert_eq!(sound_path(Os::Windows, "/ding.wav", home), None);
    assert_eq!(sound_path(Os::Windows, "/home/me/ding.wav", home), None);
    assert_eq!(sound_path(Os::Windows, "C:ding.wav", home), None);
    assert_eq!(sound_path(Os::Windows, "~/ding.wav", ""), None);
}

#[test]
fn reads_a_merged_run_whose_free_failed() {
    let Event::Message(m) = fixture("message-failed") else { panic!("not a message") };
    assert_eq!((m.kind.as_str(), m.failed, m.workspace), ("flow-merged", true, Some(2)));
}

#[test]
fn a_message_without_failed_reads_as_not_failed() {
    for name in ["message", "message-workspace"] {
        let Event::Message(m) = fixture(name) else { panic!("not a message") };
        assert!(!m.failed, "{name}");
    }
}

#[test]
fn a_bot_event_is_read_as_a_bot_event() {
    let line = crate::test_util::fixture!("bots/events.jsonl").lines().next().expect("a line");
    let Some(Event::Bot(event)) = parse_event(line) else { panic!("not a bot event") };
    assert_eq!(event.bot, "ops");
}

#[test]
fn flow_consent_exposes_the_workspace_and_pane_without_reading_the_message() {
    let data = r#"{"event":"message","kind":"flow-consent","message":"…","workspace":6,"panes":[9]}"#;
    let Some(Event::Message(request)) = parse_event(data) else { panic!("consent") };
    assert_eq!(request.kind, "flow-consent");
    assert_eq!(request.workspace, Some(6));
    assert_eq!(request.panes, [9]);
}
