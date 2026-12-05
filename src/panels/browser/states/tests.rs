use super::*;

#[test]
fn a_machine_without_chrome_is_told_how_to_fix_it() {
    assert!(chrome_missing(chrome::NO_CHROME));
}

#[test]
fn another_failure_shows_its_own_reason() {
    assert!(!chrome_missing("the browser did not open its DevTools port within 20 s"));
}

#[test]
fn on_windows_the_help_sets_the_variable_for_the_next_start_and_names_an_exe() {
    assert_eq!(variable_hint(Os::Windows), r#"setx CORNERCASE_GPUI_CHROME "C:\path\to\chrome.exe""#);
    assert_eq!(variable_hint(Os::Linux), "CORNERCASE_GPUI_CHROME=/path/to/chrome");
}

#[test]
fn the_trouble_with_the_shell_is_read_back_from_the_error() {
    let down = format!("{}, and {}", chrome::NO_CHROME, shell::failure("could not reach the download"));
    assert!(chrome_missing(&down));
    let (trouble, said) = shell_trouble(&down).expect("a trouble");
    assert_eq!(trouble, Trouble::Download);
    assert_eq!(said, "Chrome's headless shell could not be downloaded: could not reach the download");
    let old = format!(
        "{}, and {}",
        chrome::NO_CHROME,
        shell::failure("Chrome's headless shell 158.0.1.2 does not run on this Mac: it exited")
    );
    assert_eq!(shell_trouble(&old).map(|(trouble, _)| trouble), Some(Trouble::Unusable));
    assert_eq!(shell_trouble(chrome::NO_CHROME), None);
}

#[test]
fn a_shell_that_does_not_run_here_is_not_called_a_failed_download() {
    let why = "Chrome's headless shell 158.0.1.2 does not run on this Mac: it exited with status 1";
    assert_eq!(shell::failure(why), why);
    assert!(
        shell::failure("the download answered 404").starts_with("Chrome's headless shell could not be downloaded:")
    );
}

#[test]
fn on_a_mac_the_help_after_a_failed_download_starts_with_the_connection() {
    assert!(install_hint(Os::Mac, Some(Trouble::Download)).contains("Check the connection"));
    assert!(!install_hint(Os::Mac, None).contains("Check the connection"));
    assert!(!install_hint(Os::Linux, Some(Trouble::Download)).contains("Check the connection"));
    assert!(install_hint(Os::Windows, None).contains("Windows"));
}

#[test]
fn on_a_mac_where_the_shell_cannot_run_the_help_does_not_talk_about_the_connection() {
    let help = install_hint(Os::Mac, Some(Trouble::Unusable));
    assert!(help.contains("cannot run on this Mac"));
    assert!(!help.contains("connection"));
}

#[test]
fn the_everyday_note_names_the_browser_and_the_dock() {
    let note = everyday_note("Google Chrome", None);
    assert!(note.starts_with("While this panel runs Google Chrome, Google Chrome in the Dock"));
    assert!(note.contains("CORNERCASE_GPUI_CHROME"));
}

#[test]
fn the_everyday_note_starts_with_why_the_shell_was_not_used() {
    let note = everyday_note("Chromium", Some("the download answered 404"));
    assert!(note.starts_with("Chrome's headless shell could not be downloaded: the download answered 404. While"));
    let broken = everyday_note("Chromium", Some("Chrome's headless shell 158.0.1.2 does not run on this Mac: x"));
    assert!(broken.starts_with("Chrome's headless shell 158.0.1.2 does not run on this Mac: x. While"));
    assert!(!broken.contains("could not be downloaded"));
    assert!(!broken.contains("leaves yours alone"));
    assert!(note.contains("leaves yours alone"));
}

#[test]
fn a_failed_switch_that_did_not_run_is_what_the_callout_shows() {
    assert_eq!(shown_fallback(Some("the download answered 404"), None), Some("the download answered 404"));
    let broken = "Chrome's headless shell 158.0.1.2 does not run on this Mac: x";
    assert_eq!(shown_fallback(Some("the download answered 404"), Some(broken)), Some(broken));
    assert_eq!(shown_fallback(None, Some(broken)), Some(broken));
    assert_eq!(shown_fallback(None, None), None);
}
