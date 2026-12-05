use std::path::{Path, PathBuf};

use super::*;

#[test]
fn the_active_port_file_gives_the_browser_address() {
    let endpoint = active_port("9222\n/devtools/browser/1b2c\n").expect("parses");
    assert_eq!(endpoint, Endpoint { port: 9222, url: "ws://127.0.0.1:9222/devtools/browser/1b2c".into() });
}

#[test]
fn an_active_port_file_without_a_path_is_not_ready() {
    assert_eq!(active_port("9222\n"), None);
    assert_eq!(active_port("0\n/devtools/browser/x\n"), None);
}

#[test]
fn chrome_runs_headless_on_its_own_profile_and_port_without_a_first_page() {
    let args = args(Os::CURRENT, Path::new("/tmp/profile"), 9333);
    assert!(args.contains(&"--headless".into()));
    assert!(args.contains(&"--user-data-dir=/tmp/profile".into()));
    assert!(args.contains(&"--remote-debugging-port=9333".into()));
    assert_eq!(args.last().and_then(|arg| arg.to_str()), Some("--no-startup-window"));
}

#[cfg(unix)]
#[test]
fn a_profile_whose_path_is_not_utf8_reaches_chrome_byte_for_byte() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt as _;

    let profile = Path::new(OsStr::from_bytes(b"/home/caf\xe9/snap/chromium/common/cornercase-gpui-browser"));
    let args = args(Os::Linux, profile, 9222);
    let dir = args.iter().find(|arg| arg.as_bytes().starts_with(b"--user-data-dir="));
    assert_eq!(dir.map(|arg| &arg.as_bytes()[16..]), Some(profile.as_os_str().as_bytes()));
}

#[test]
fn chrome_never_asks_for_the_keychain_or_the_keyring() {
    let mac = args(Os::Mac, Path::new("/p"), 9222);
    assert!(mac.contains(&"--use-mock-keychain".into()));
    let linux = args(Os::Linux, Path::new("/p"), 9222);
    assert!(linux.contains(&"--password-store=basic".into()));
    assert!(!linux.contains(&"--use-mock-keychain".into()));
}

#[test]
fn a_snap_is_known_by_its_command_or_by_the_script_that_runs_it() {
    let snap = Path::new("/usr/bin/snap");
    let command = |exe: &str, real: &Path, head: &[u8]| snap_command(Path::new(exe), real, head);
    assert_eq!(command("/snap/bin/chromium", snap, b"\x7fELF").as_deref(), Some("chromium"));
    assert_eq!(command("/home/me/bin/chromium.chromedriver", snap, b"").as_deref(), Some("chromium.chromedriver"));
    let wrapper = b"#!/bin/sh\nif ! [ -x /snap/bin/chromium ]; then exit 1; fi\nexec /snap/bin/chromium \"$@\"\n";
    let real = Path::new("/usr/bin/chromium-browser");
    assert_eq!(command("/usr/bin/chromium-browser", real, wrapper).as_deref(), Some("chromium"));
    assert_eq!(command("/usr/bin/x", real, b"#!/bin/sh\n  \"/snap/bin/brave\" \"$@\"\n").as_deref(), Some("brave"));
    let debian = Path::new("/usr/lib/chromium/chromium");
    assert_eq!(command("/usr/bin/chromium", debian, b"\x7fELF"), None);
    let plain_script = b"#!/bin/sh\nexec /usr/lib/chromium/chromium \"$@\"\n";
    assert_eq!(command("/usr/bin/chromium-browser", real, plain_script), None);
}

#[test]
fn a_snap_run_after_its_check_on_one_line_still_counts() {
    let real = Path::new("/usr/local/bin/chromium");
    let one_line = b"#!/bin/sh\n[ -x /snap/bin/chromium ] && exec /snap/bin/chromium \"$@\"\nexec /usr/bin/false\n";
    assert_eq!(snap_command(real, real, one_line).as_deref(), Some("chromium"));
}

#[test]
fn a_script_that_only_checks_for_a_snap_runs_its_own_browser() {
    let real = Path::new("/usr/local/bin/chromium");
    let script = b"#!/bin/sh\nif [ -x /snap/bin/chromium ]; then echo 'the snap is here too' >&2; fi\n\
                   exec /usr/lib/chromium/chromium \"$@\"\n";
    assert_eq!(snap_command(real, real, script), None);
}

#[test]
fn a_snap_is_named_by_its_command_or_by_the_command_its_alias_points_to() {
    assert_eq!(snap_name("chromium", Some(Path::new("/usr/bin/snap"))).as_deref(), Some("chromium"));
    assert_eq!(snap_name("chromium.chromedriver", None).as_deref(), Some("chromium"));
    assert_eq!(snap_name("google-chrome", Some(Path::new("chromium"))).as_deref(), Some("chromium"));
    assert_eq!(snap_name("chromedriver", Some(Path::new("chromium.chromedriver"))).as_deref(), Some("chromium"));
    assert_eq!(snap_name("", None), None);
}

fn errors_kept(said: &[u8]) -> Option<String> {
    let kept = Mutex::new(Said::default());
    keep_errors(std::io::Cursor::new(said), &kept);
    assert!(kept.lock().ended);
    kept.into_inner().error
}

#[test]
fn a_browser_that_stops_as_it_starts_gives_its_last_error() {
    let said = b"\n[5887:5887:1104/112642.487358:ERROR:zygote_host_impl_linux.cc:130] No usable sandbox! Install it.\n\
                [5887:5900:1104/112642.5:WARNING:bus.cc:408] Failed to connect to the bus\nDevTools listening on ws://x\n";
    assert_eq!(errors_kept(said).as_deref(), Some("No usable sandbox! Install it."));
    assert_eq!(errors_kept(b"DevTools listening on ws://127.0.0.1:9222/devtools/browser/x\n"), None);
}

#[test]
fn only_the_last_error_is_kept_however_long_the_browser_talks() {
    let mut said = Vec::new();
    for n in 0..2000 {
        said.extend(format!("[1:1:1104/1.0:ERROR:x.cc:1] error {n}\n[1:1:1104/1.0:INFO:x.cc:1] chatter\n").bytes());
    }
    said.extend(std::iter::repeat_n(b'x', 100_000));
    said.extend(b"\n[1:1:1104/1.0:FATAL:y.cc:2] the end\n");
    assert_eq!(errors_kept(&said).as_deref(), Some("the end"));
}

#[test]
fn a_snap_keeps_its_profile_where_its_confinement_lets_it_write() {
    let profile = snap_profile(Path::new("/home/me"), "chromium");
    assert_eq!(profile, Path::new("/home/me/snap/chromium/common/cornercase-gpui-browser"));
}

const CHROME_APP: &str = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";

#[test]
fn the_browser_and_its_profile_are_chosen_once_one_is_found() {
    use std::cell::Cell;

    let cell = OnceLock::new();
    let linux = (Os::Linux, false);
    assert!(chosen_in(&cell, linux, || None).is_none());
    let found = chosen_in(&cell, linux, || Some(PathBuf::from("/nowhere/chromium"))).expect("a browser");
    assert_eq!(found.exe, Path::new("/nowhere/chromium"));
    let looked = Cell::new(false);
    let kept = chosen_in(&cell, linux, || {
        looked.set(true);
        Some(PathBuf::from("/elsewhere/chrome"))
    });
    assert_eq!(kept.map(|chosen| chosen.exe), Some(PathBuf::from("/nowhere/chromium")));
    assert!(!looked.get());
}

#[test]
fn an_everyday_browser_is_not_kept_as_the_choice_so_a_shell_found_later_wins() {
    let cell = OnceLock::new();
    let first = chosen_in(&cell, (Os::Mac, false), || Some(PathBuf::from(CHROME_APP))).expect("a browser");
    assert_eq!(first.exe, Path::new(CHROME_APP));
    assert!(cell.get().is_none());
    let shell = PathBuf::from("/s/158.0.1.2/chrome-headless-shell-mac-arm64/chrome-headless-shell");
    let later = chosen_in(&cell, (Os::Mac, false), || Some(shell.clone())).expect("the shell");
    assert_eq!(later.exe, shell);
    assert_eq!(cell.get().map(|chosen| chosen.exe.clone()), Some(shell));
}

#[test]
fn a_browser_the_person_pinned_is_kept_even_when_it_is_an_everyday_one() {
    let cell = OnceLock::new();
    assert!(chosen_in(&cell, (Os::Mac, true), || Some(PathBuf::from(CHROME_APP))).is_some());
    assert_eq!(cell.get().map(|chosen| chosen.exe.clone()), Some(PathBuf::from(CHROME_APP)));
}

#[test]
fn the_profile_is_the_one_chosen_with_the_browser() {
    let cell = OnceLock::new();
    let chosen = Chosen { exe: PathBuf::from("/nowhere/chromium"), profile: PathBuf::from("/chosen/profile") };
    assert!(cell.set(chosen).is_ok());
    assert_eq!(profile_in(&cell), Path::new("/chosen/profile"));
}

#[test]
fn the_singleton_lock_names_the_browser_pid() {
    assert_eq!(lock_pid("my-mac.local-48213"), Some(48213));
    assert_eq!(lock_pid("nohyphen"), None);
}

#[test]
fn on_a_mac_chrome_is_looked_for_in_both_applications_folders() {
    let found = candidates(Os::Mac, Path::new("/Users/me"), &|_| None);
    assert!(found.contains(&PathBuf::from(CHROME_APP)));
    assert!(found.contains(&PathBuf::from("/Users/me/Applications/Chromium.app/Contents/MacOS/Chromium")));
}

#[test]
fn on_a_mac_chrome_for_testing_comes_before_chromium_and_chromium_before_google_chrome() {
    let found = candidates(Os::Mac, Path::new("/Users/me"), &|_| None);
    let at = |app: &str| {
        let path = format!("/Applications/{app}.app/Contents/MacOS/{app}");
        found.iter().position(|p| p == Path::new(&path)).expect("looked for")
    };
    assert!(at("Google Chrome for Testing") < at("Chromium"));
    assert!(at("Chromium") < at("Google Chrome"));
    assert!(at("Google Chrome") < at("Microsoft Edge"));
    let user =
        PathBuf::from("/Users/me/Applications/Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing");
    assert!(found.contains(&user));
}

#[test]
fn on_a_mac_a_kept_headless_shell_comes_before_any_application() {
    let shell = PathBuf::from("/s/158.0.1.2/chrome-headless-shell-mac-arm64/chrome-headless-shell");
    let apps = [PathBuf::from(CHROME_APP)];
    let there = |_: &Path| true;
    let on_path = || Some(PathBuf::from("/usr/local/bin/chrome"));
    assert_eq!(pick(Some(shell.clone()), &apps, &there, &on_path), Some(shell));
    assert_eq!(pick(None, &apps, &there, &on_path), Some(PathBuf::from(CHROME_APP)));
    assert_eq!(pick(None, &apps, &|_| false, &on_path), Some(PathBuf::from("/usr/local/bin/chrome")));
    assert_eq!(pick(None, &[], &there, &|| None), None);
}

#[test]
fn only_a_mac_keeps_a_headless_shell_of_its_own() {
    assert_eq!(own_shell(Os::Linux, Path::new("/s")), None);
    assert_eq!(own_shell(Os::Windows, Path::new("/s")), None);
}

#[test]
fn an_everyday_browser_is_named_only_on_a_mac_and_never_chrome_for_testing_or_the_shell() {
    assert_eq!(everyday_name(Os::Mac, Path::new(CHROME_APP)), Some("Google Chrome"));
    let brave = Path::new("/Users/me/Applications/Brave Browser.app/Contents/MacOS/Brave Browser");
    assert_eq!(everyday_name(Os::Mac, brave), Some("Brave Browser"));
    assert_eq!(everyday_name(Os::Linux, Path::new(CHROME_APP)), None);
    let testing = "/Applications/Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing";
    assert_eq!(everyday_name(Os::Mac, Path::new(testing)), None);
    let shell = "/s/158.0.1.2/chrome-headless-shell-mac-arm64/chrome-headless-shell";
    assert_eq!(everyday_name(Os::Mac, Path::new(shell)), None);
    assert_eq!(everyday_name(Os::Mac, Path::new("/opt/homebrew/bin/chromium")), None);
}

#[cfg(unix)]
#[test]
fn a_link_to_an_everyday_browser_is_one_too() {
    let dir = scratch_profile("link");
    let real = dir.join("Chromium.app/Contents/MacOS/Chromium");
    fs::create_dir_all(real.parent().expect("its folder")).expect("folders");
    fs::write(&real, b"").expect("a program");
    let link = dir.join("chromium");
    std::os::unix::fs::symlink(&real, &link).expect("a link");
    assert_eq!(everyday_name(Os::Mac, &link), Some("Chromium"));
    assert_eq!(everyday_name(Os::Linux, &link), None);
    let _ = fs::remove_dir_all(&dir);
}

fn chosen(exe: &str) -> Chosen {
    Chosen { exe: PathBuf::from(exe), profile: PathBuf::from("/p") }
}

fn shell_path() -> PathBuf {
    PathBuf::from("/s/158.0.1.2/chrome-headless-shell-mac-arm64/chrome-headless-shell")
}

fn offline() -> Result<PathBuf> {
    bail!("could not reach the download")
}

fn never() -> Result<PathBuf> {
    panic!("nothing should be downloaded")
}

#[test]
fn on_a_mac_with_only_an_everyday_browser_the_shell_is_downloaded_and_used() {
    let downloaded = || Ok(shell_path());
    let launch =
        to_launch(&OnceLock::new(), (Os::Mac, false), Some(chosen(CHROME_APP)), downloaded).expect("a browser");
    assert_eq!(launch.exe, shell_path());
    assert_eq!(launch.fallback, None);
    let none = to_launch(&OnceLock::new(), (Os::Mac, false), None, downloaded).expect("a browser");
    assert_eq!(none.exe, shell_path());
}

#[test]
fn on_a_mac_a_failed_download_falls_back_to_the_everyday_browser_and_says_why() {
    let launch = to_launch(&OnceLock::new(), (Os::Mac, false), Some(chosen(CHROME_APP)), offline).expect("a browser");
    assert_eq!(launch.exe, Path::new(CHROME_APP));
    assert_eq!(launch.fallback.as_deref(), Some("could not reach the download"));
}

#[test]
fn on_a_mac_with_no_browser_and_no_download_the_panel_reads_as_no_chrome_with_the_reason() {
    let Err(e) = to_launch(&OnceLock::new(), (Os::Mac, false), None, offline) else { panic!("it should fail") };
    let why = format!("{e:#}");
    assert!(super::super::states::chrome_missing(&why));
    let said = super::super::states::shell_trouble(&why).map(|(_, said)| said.to_string());
    assert_eq!(said.as_deref(), Some("Chrome's headless shell could not be downloaded: could not reach the download"));
}

#[test]
fn a_pinned_browser_another_system_or_a_browser_that_is_not_an_everyday_one_never_downloads() {
    let testing = "/Applications/Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing";
    assert_eq!(
        to_launch(&OnceLock::new(), (Os::Mac, true), Some(chosen(CHROME_APP)), never).expect("a browser").exe,
        Path::new(CHROME_APP)
    );
    assert_eq!(
        to_launch(&OnceLock::new(), (Os::Mac, false), Some(chosen(testing)), never).expect("a browser").exe,
        Path::new(testing)
    );
    assert_eq!(
        to_launch(&OnceLock::new(), (Os::Linux, false), Some(chosen("/usr/bin/chromium")), never)
            .expect("a browser")
            .exe,
        Path::new("/usr/bin/chromium")
    );
    assert!(to_launch(&OnceLock::new(), (Os::Linux, false), None, never).is_err());
    assert!(to_launch(&OnceLock::new(), (Os::Windows, false), None, never).is_err());
    assert!(to_launch(&OnceLock::new(), (Os::Mac, true), None, never).is_err());
}

#[test]
fn a_started_browser_is_everyday_unless_pinned_and_kept_only_under_the_shell_folder() {
    let endpoint = || Endpoint { port: 9222, url: "ws://127.0.0.1:9222/devtools/browser/x".into() };
    let profile = Path::new("/tmp/check/browser");
    let chrome = started(Os::Mac, endpoint(), Some(Path::new(CHROME_APP)), (false, profile));
    assert_eq!(chrome.everyday.as_deref(), Some("Google Chrome"));
    assert!(!chrome.kept);
    let pinned = started(Os::Mac, endpoint(), Some(Path::new(CHROME_APP)), (true, profile));
    assert_eq!(pinned.everyday, None);
    let shell =
        Path::new("/tmp/check/chrome-headless-shell/158.0.1.2/chrome-headless-shell-mac-arm64/chrome-headless-shell");
    let kept = started(Os::Mac, endpoint(), Some(shell), (false, profile));
    assert!(kept.kept);
    assert!(!started(Os::Mac, endpoint(), Some(shell), (true, profile)).kept);
    assert_eq!(kept.everyday, None);
    assert_eq!(started(Os::Linux, endpoint(), Some(Path::new(CHROME_APP)), (false, profile)).everyday, None);
    assert_eq!(started(Os::Mac, endpoint(), None, (false, profile)).everyday, None);
}

#[test]
fn the_launch_lock_is_held_by_one_window_at_a_time() {
    let profile = scratch_profile("launch-lock");
    let first = take_launch_lock(&profile, &|_| {}).expect("the lock");
    let second = open_launch_lock(&profile).expect("opens");
    assert!(second.try_lock().is_err());
    drop(first);
    assert!(second.try_lock().is_ok());
    let _ = fs::remove_dir_all(&profile);
}

#[cfg(unix)]
#[test]
fn a_stale_lock_is_cleared_only_before_a_shell_that_makes_none() {
    let profile = scratch_profile("stale-lock");
    let lock = profile.join(SINGLETON_LOCK);
    std::os::unix::fs::symlink("host-1", &lock).expect("a lock");
    clear_stale_lock(Path::new(CHROME_APP), &profile);
    assert!(lock.symlink_metadata().is_ok());
    clear_stale_lock(Path::new("/s/158.0.1.2/chrome-headless-shell-mac-arm64/chrome-headless-shell"), &profile);
    assert!(lock.symlink_metadata().is_err());
    let _ = fs::remove_dir_all(&profile);
}

fn windows_folders(name: &str) -> Option<OsString> {
    match name {
        "ProgramFiles" => Some(r"C:\Program Files".into()),
        "ProgramFiles(x86)" => Some(r"C:\Program Files (x86)".into()),
        "LOCALAPPDATA" => Some(r"C:\Users\me\AppData\Local".into()),
        _ => None,
    }
}

fn windows_candidates() -> Vec<String> {
    let found = candidates(Os::Windows, Path::new(r"C:\Users\me"), &windows_folders);
    found.iter().map(|path| path.to_string_lossy().into_owned()).collect()
}

#[test]
fn on_windows_each_browser_is_looked_for_per_machine_then_per_user() {
    let found = windows_candidates();
    assert_eq!(
        found[..3],
        [
            r"C:\Program Files\Google\Chrome\Application\chrome.exe",
            r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
            r"C:\Users\me\AppData\Local\Google\Chrome\Application\chrome.exe",
        ]
    );
    assert!(found.contains(&r"C:\Users\me\AppData\Local\Google\Chrome SxS\Application\chrome.exe".to_string()));
    assert!(found.contains(&r"C:\Users\me\AppData\Local\Chromium\Application\chrome.exe".to_string()));
    assert!(found.contains(&r"C:\Program Files\BraveSoftware\Brave-Browser\Application\brave.exe".to_string()));
}

#[test]
fn on_windows_edge_comes_after_every_browser_installed_on_purpose() {
    let found = windows_candidates();
    let first_edge = found.iter().position(|path| path.ends_with(r"\msedge.exe")).expect("edge is looked for");
    assert!(found[first_edge..].iter().all(|path| path.ends_with(r"Microsoft\Edge\Application\msedge.exe")));
    assert!(found.contains(&r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe".to_string()));
}

#[test]
fn on_windows_a_folder_that_is_not_set_is_skipped_and_one_ending_in_a_separator_is_not_doubled() {
    let only_root = |name: &str| (name == "ProgramFiles").then(|| OsString::from(r"D:\"));
    let found = candidates(Os::Windows, Path::new(r"C:\Users\me"), &only_root);
    assert_eq!(found.first().map(PathBuf::as_path), Some(Path::new(r"D:\Google\Chrome\Application\chrome.exe")));
    assert_eq!(found.len(), WINDOWS_APPS.len());
}

#[test]
fn on_linux_chrome_is_only_looked_for_on_the_path() {
    assert_eq!(candidates(Os::Linux, Path::new("/home/me"), &windows_folders), Vec::<PathBuf>::new());
}

#[test]
fn on_windows_the_path_is_searched_for_exe_names() {
    assert!(path_names(Os::Windows).iter().all(|name| Path::new(name).extension().is_some_and(|e| e == "exe")));
    assert!(path_names(Os::Windows).contains(&"msedge.exe"));
    assert!(path_names(Os::Linux).contains(&"google-chrome-stable"));
}

#[test]
fn on_windows_chrome_logs_its_errors_to_the_pipe_and_asks_for_no_keyring() {
    let windows = args(Os::Windows, Path::new(r"C:\p"), 9222);
    assert!(windows.contains(&"--enable-logging=stderr".into()));
    assert!(windows.contains(&"--log-level=2".into()));
    assert!(!windows.iter().any(|arg| arg == "--use-mock-keychain" || arg == "--password-store=basic"));
    assert_eq!(windows.last().and_then(|arg| arg.to_str()), Some("--no-startup-window"));
    assert!(!args(Os::Linux, Path::new("/p"), 9222).contains(&"--enable-logging=stderr".into()));
}

#[test]
fn on_windows_a_profile_with_spaces_and_accents_is_one_argument() {
    let profile = Path::new(r"C:\Users\José Núñez\AppData\Local\cornercase-gpui\browser");
    let args = args(Os::Windows, profile, 9222);
    let dirs: Vec<&OsString> = args.iter().filter(|arg| arg.to_string_lossy().contains("José")).collect();
    assert_eq!(dirs, [&OsString::from(r"--user-data-dir=C:\Users\José Núñez\AppData\Local\cornercase-gpui\browser")]);
}

#[cfg(windows)]
#[test]
fn a_profile_whose_path_is_not_unicode_reaches_chrome_unit_for_unit() {
    use std::os::windows::ffi::{OsStrExt as _, OsStringExt as _};

    let wide: Vec<u16> = r"C:\caf".encode_utf16().chain([0xd800]).collect();
    let profile = PathBuf::from(OsString::from_wide(&wide));
    let args = args(Os::Windows, &profile, 9222);
    let flag: Vec<u16> = "--user-data-dir=".encode_utf16().collect();
    let dir = args.iter().map(|arg| arg.encode_wide().collect::<Vec<u16>>()).find(|arg| arg.starts_with(&flag));
    assert_eq!(dir.map(|arg| arg[flag.len()..].to_vec()), Some(wide));
}

fn skip_head(reader: &mut impl BufRead) {
    let mut line = String::new();
    while reader.read_line(&mut line).is_ok_and(|read| read > 0) && !line.trim().is_empty() {
        line.clear();
    }
}

fn fake_devtools() -> (u16, std::thread::JoinHandle<String>) {
    let listener = TcpListener::bind(("127.0.0.1", 0)).expect("a port");
    let port = listener.local_addr().expect("its address").port();
    let served = std::thread::spawn(move || {
        let mut asked = BufReader::new(listener.accept().expect("asked for its version").0);
        skip_head(&mut asked);
        let body = format!(r#"{{"webSocketDebuggerUrl":"ws://127.0.0.1:{port}/devtools/browser/b"}}"#);
        let answer = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{body}", body.len());
        asked.get_mut().write_all(answer.as_bytes()).expect("answers");
        let mut socket = BufReader::new(listener.accept().expect("opened its socket").0);
        skip_head(&mut socket);
        socket.get_mut().write_all(b"HTTP/1.1 101 Switching Protocols\r\n\r\n").expect("upgrades");
        let Ok(Message::Text(request)) = socket::read_message(&mut socket) else { return String::new() };
        socket.get_mut().write_all(&socket::encode(1, br#"{"id":1,"result":{}}"#, None)).expect("replies");
        request
    });
    (port, served)
}

fn scratch_profile(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cornercase-gpui-{name}-{}", std::process::id()));
    fs::create_dir_all(&dir).expect("a profile");
    dir
}

#[test]
fn on_windows_the_browser_is_asked_to_close_through_its_devtools_socket() {
    let (port, served) = fake_devtools();
    assert_eq!(close_through_devtools(port), Some(()));
    let request: serde_json::Value = serde_json::from_str(&served.join().expect("served")).expect("json");
    assert_eq!(request["method"], "Browser.close");
}

#[test]
fn a_browser_that_does_not_answer_is_not_asked_to_close() {
    let port = TcpListener::bind(("127.0.0.1", 0)).expect("a port").local_addr().expect("its address").port();
    assert_eq!(close_through_devtools(port), None);
}

#[cfg(windows)]
#[test]
fn on_windows_stopping_asks_the_profile_s_browser_on_its_port_rather_than_signalling_a_pid() {
    let (port, served) = fake_devtools();
    let profile = scratch_profile("stop");
    fs::write(profile.join(PORT_FILE), port.to_string()).expect("the port file");
    assert!(ask_to_stop(Os::Windows, std::process::id(), &profile));
    assert!(served.join().expect("served").contains("Browser.close"));
    fs::remove_file(profile.join(PORT_FILE)).expect("the port file goes");
    assert!(!ask_to_stop(Os::Windows, std::process::id(), &profile));
    let _ = fs::remove_dir_all(&profile);
}

#[test]
fn on_windows_a_port_another_program_listens_on_is_never_asked_to_close() {
    let (port, _served) = fake_devtools();
    let profile = scratch_profile("not-ours");
    fs::write(profile.join(PORT_FILE), port.to_string()).expect("the port file");
    assert!(!ask_to_stop(Os::Windows, std::process::id() + 1, &profile));
    let _ = fs::remove_dir_all(&profile);
}

#[test]
fn a_browser_without_a_singleton_lock_is_found_by_the_pid_the_window_wrote() {
    let profile = scratch_profile("pid-file");
    assert_eq!(browser_pid(&profile), None);
    fs::write(profile.join(BROWSER_PID), format!("{}\n", std::process::id())).expect("the pid file");
    assert_eq!(browser_pid(&profile), Some(std::process::id()));
    let _ = fs::remove_dir_all(&profile);
}

#[cfg(unix)]
#[test]
fn chrome_s_own_singleton_lock_wins_over_the_window_s_pid_file() {
    let profile = scratch_profile("lock-wins");
    fs::write(profile.join(BROWSER_PID), "1").expect("the pid file");
    std::os::unix::fs::symlink(format!("host-{}", std::process::id()), profile.join(SINGLETON_LOCK)).expect("a lock");
    assert_eq!(browser_pid(&profile), Some(std::process::id()));
    let _ = fs::remove_dir_all(&profile);
}

#[test]
fn the_version_answer_names_the_browser_socket_on_localhost() {
    let response = "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"Browser\": \"Chrome/156\", \"webSocketDebuggerUrl\": \"ws://localhost:9222/devtools/browser/abc\"}";
    assert_eq!(
        browser_url(response, 9222),
        Some(Endpoint { port: 9222, url: "ws://127.0.0.1:9222/devtools/browser/abc".into() })
    );
}

#[test]
fn an_answer_without_a_socket_is_not_a_browser() {
    assert_eq!(browser_url("HTTP/1.1 404 Not Found\r\n\r\nnope", 9222), None);
}

#[test]
fn a_response_is_read_up_to_its_length_even_on_an_open_connection() {
    let text = "HTTP/1.1 200 OK\r\nContent-Length:5\r\n\r\nhello and more";
    assert_eq!(read_response(&mut std::io::Cursor::new(text)).as_deref(), Some("hello"));
}

const NO_SUCH_PID: &str = "4294967295";

#[test]
fn stopping_the_profile_s_browser_holds_the_launch_lock_so_a_restart_waits_for_it() {
    let profile = scratch_profile("while-alone");
    let other = open_launch_lock(&profile).expect("opens");
    let held = while_alone(&profile, || other.try_lock().is_err()).expect("the lock");
    assert!(held);
    assert!(other.try_lock().is_ok());
    let _ = fs::remove_dir_all(&profile);
}

#[test]
fn stopping_a_browser_that_is_gone_still_forgets_the_owner_and_the_pid() {
    let profile = scratch_profile("forget");
    fs::write(profile.join(OWNER), std::process::id().to_string()).expect("the owner");
    fs::write(profile.join(BROWSER_PID), NO_SUCH_PID).expect("the pid");
    fs::write(profile.join(PORT_FILE), "9222").expect("the port");
    stop_profile_browser(&profile).expect("nothing to stop");
    assert!(!profile.join(OWNER).exists());
    assert!(!profile.join(BROWSER_PID).exists());
    assert!(profile.join(PORT_FILE).exists());
    let _ = fs::remove_dir_all(&profile);
}

#[test]
fn the_pid_file_of_a_browser_that_replaced_the_stopped_one_is_kept() {
    let profile = scratch_profile("replaced");
    fs::write(profile.join(BROWSER_PID), std::process::id().to_string()).expect("the new browser's pid");
    forget(&profile, Some(u32::MAX));
    assert!(profile.join(BROWSER_PID).exists());
    forget(&profile, Some(std::process::id()));
    assert!(!profile.join(BROWSER_PID).exists());
    let _ = fs::remove_dir_all(&profile);
}

#[test]
fn a_launch_lock_that_cannot_be_taken_stops_the_start_instead_of_going_on_without_it() {
    let profile = scratch_profile("no-lock").join("missing");
    assert!(take_launch_lock(&profile, &|_| {}).is_err());
    assert!(while_alone(&profile, || ()).is_err());
}

fn kept_shell(root: &Path, version: &str) -> PathBuf {
    let platform = shell::platform(Os::Mac, std::env::consts::ARCH).expect("a Mac architecture");
    let program = shell::binary(root, version, platform);
    fs::create_dir_all(program.parent().expect("its folder")).expect("folders");
    fs::write(&program, b"").expect("a program");
    program
}

#[test]
fn a_shell_swept_by_another_window_is_replaced_by_the_newest_one_kept() {
    let profile = scratch_profile("reselect").join("browser");
    let root = shell::root(&profile);
    let gone = Chosen { exe: shell::binary(&root, "157.0.1.1", "mac-arm64"), profile: profile.clone() };
    let newer = kept_shell(&root, "158.0.2.1");
    let picked = reselect(Os::Mac, false, Some(gone), &profile, || None).expect("a browser");
    assert_eq!(picked.exe, newer);
    let _ = fs::remove_dir_all(root.parent().expect("the folder"));
}

#[test]
fn a_kept_shell_wins_over_a_chrome_for_testing_cached_before_it_was_there() {
    let profile = scratch_profile("reselect-testing").join("browser");
    let root = shell::root(&profile);
    let testing = scratch_profile("reselect-testing-app").join("Chrome");
    fs::write(&testing, b"").expect("a program");
    let cached = Chosen { exe: testing.clone(), profile: profile.clone() };
    let shell = kept_shell(&root, "158.0.2.1");
    assert_eq!(reselect(Os::Mac, false, Some(cached.clone()), &profile, || None).map(|c| c.exe), Some(shell));
    assert_eq!(reselect(Os::Mac, true, Some(cached), &profile, || None).map(|c| c.exe), Some(testing));
    let _ = fs::remove_dir_all(root.parent().expect("the folder"));
}

#[test]
fn a_cached_browser_that_is_gone_is_looked_for_again() {
    let profile = scratch_profile("reselect-linux").join("browser");
    let gone = Chosen { exe: PathBuf::from("/nowhere/chromium"), profile: profile.clone() };
    let found = reselect(Os::Linux, false, Some(gone), &profile, || Some(PathBuf::from("/elsewhere/chrome")));
    assert_eq!(found.map(|c| c.exe), Some(PathBuf::from("/elsewhere/chrome")));
    assert!(reselect(Os::Linux, false, None, &profile, || None).is_none());
    let _ = fs::remove_dir_all(profile.parent().expect("the folder"));
}

#[test]
fn a_window_that_finds_the_lock_free_does_not_say_it_waits() {
    use std::cell::Cell;

    let profile = scratch_profile("not-waiting");
    let told = Cell::new(false);
    let lock = take_launch_lock(&profile, &|step| told.set(matches!(step, Step::Waiting)));
    assert!(lock.is_ok());
    assert!(!told.get());
    let _ = fs::remove_dir_all(&profile);
}

#[test]
fn a_download_that_finishes_is_launched_even_when_an_older_shell_was_cached() {
    let cell = OnceLock::new();
    let _ = cell.set(chosen("/s/157.0.1.1/chrome-headless-shell-mac-arm64/chrome-headless-shell"));
    let downloaded = || Ok(shell_path());
    let launch = to_launch(&cell, (Os::Mac, false), Some(chosen(CHROME_APP)), downloaded).expect("a browser");
    assert_eq!(launch.exe, shell_path());
}

#[test]
fn a_file_system_without_locks_stops_the_start_and_says_how_to_move_the_profile() {
    let why = std::io::Error::from(std::io::ErrorKind::Unsupported);
    let said = lock_failed(Path::new("/p/browser"), &why).to_string();
    assert!(said.contains("/p/browser"));
    assert!(said.contains("CORNERCASE_GPUI_BROWSER_PROFILE"));
}

#[test]
fn the_browser_is_chosen_after_the_launch_lock_is_taken_not_before() {
    let profile = scratch_profile("choose-alone").join("browser");
    fs::create_dir_all(&profile).expect("a profile");
    let root = shell::root(&profile);
    let old = kept_shell(&root, "157.0.1.1");
    let cached = Chosen { exe: old, profile: profile.clone() };
    let held = take_launch_lock(&profile, &|_| {}).expect("the lock");
    let (told, waiting) = std::sync::mpsc::channel();
    let at = profile.clone();
    let window = std::thread::spawn(move || {
        let step = |step: Step| assert!(matches!(step, Step::Waiting) && told.send(()).is_ok());
        choose_alone(&at, &step, (Os::Mac, false), Some(cached), || None).map(|(_, chosen)| chosen)
    });
    waiting.recv_timeout(Duration::from_secs(30)).expect("the window waits for the lock");
    fs::remove_dir_all(root.join("157.0.1.1")).expect("swept by the other window");
    let newer = kept_shell(&root, "158.0.2.1");
    drop(held);
    let chosen = window.join().expect("the window's thread").expect("the lock");
    assert_eq!(chosen.map(|c| c.exe), Some(newer));
    let _ = fs::remove_dir_all(root.parent().expect("the folder"));
}

#[test]
fn a_window_that_starts_while_another_quits_writes_its_pid_after_the_cleanup_not_before() {
    let profile = scratch_profile("quit-race");
    fs::write(profile.join(BROWSER_PID), u32::MAX.to_string()).expect("the old browser's pid");
    let (told, waiting) = std::sync::mpsc::channel();
    let at = profile.clone();
    let mut starting = None;
    stop_and_forget(&profile, u32::MAX, Duration::from_secs(30), || {
        starting = Some(std::thread::spawn(move || {
            let step = |_: Step| assert!(told.send(()).is_ok());
            let _lock = take_launch_lock(&at, &step).expect("the lock once the quit is done");
            fs::write(at.join(BROWSER_PID), std::process::id().to_string()).expect("the new browser's pid");
        }));
        waiting.recv_timeout(Duration::from_secs(30)).expect("the start waits for the quit");
        true
    });
    starting.expect("a start").join().expect("the start's thread");
    let kept = fs::read_to_string(profile.join(BROWSER_PID)).expect("the new pid survives the cleanup");
    assert_eq!(kept, std::process::id().to_string());
    let _ = fs::remove_dir_all(&profile);
}

#[test]
fn quitting_stops_the_browser_but_removes_nothing_when_it_cannot_take_the_lock_in_time() {
    let profile = scratch_profile("quit-busy");
    let busy = take_launch_lock(&profile, &|_| {}).expect("the lock");
    assert!(lock_within(&profile, Duration::ZERO).is_none());
    let mut stopped = false;
    fs::write(profile.join(BROWSER_PID), u32::MAX.to_string()).expect("the pid");
    stop_and_forget(&profile, u32::MAX, Duration::ZERO, || {
        stopped = true;
        true
    });
    assert!(stopped);
    assert!(profile.join(BROWSER_PID).exists());
    drop(busy);
    assert!(lock_within(&profile, Duration::ZERO).is_some());
    let _ = fs::remove_dir_all(&profile);
}

#[test]
fn quitting_keeps_the_pid_of_a_browser_that_is_still_alive() {
    let profile = scratch_profile("quit-alive");
    fs::write(profile.join(BROWSER_PID), u32::MAX.to_string()).expect("the pid");
    fs::write(profile.join(OWNER), std::process::id().to_string()).expect("the owner");
    stop_and_forget(&profile, u32::MAX, Duration::from_secs(30), || false);
    assert!(profile.join(BROWSER_PID).exists());
    assert!(profile.join(OWNER).exists());
    stop_and_forget(&profile, u32::MAX, Duration::from_secs(30), || true);
    assert!(!profile.join(BROWSER_PID).exists());
    assert!(!profile.join(OWNER).exists());
    let _ = fs::remove_dir_all(&profile);
}

#[test]
fn a_record_of_a_browser_that_died_does_not_hide_the_one_now_serving_the_profile() {
    let profile = scratch_profile("switch-replaced");
    fs::write(profile.join(BROWSER_PID), std::process::id().to_string()).expect("the pid of another start's browser");
    let stopped = std::cell::RefCell::new(Vec::new());
    let stop = |pid: u32, _: &Path| {
        stopped.borrow_mut().push(pid);
        true
    };
    let died = Owned { child: None, pid: Some(u32::MAX) };
    stop_owned(died, &profile, &stop).expect("the browser that serves the profile is stopped");
    assert_eq!(*stopped.borrow(), [std::process::id()]);
    assert!(!profile.join(BROWSER_PID).exists());
    let _ = fs::remove_dir_all(&profile);
}

#[test]
fn a_switch_with_nothing_running_stops_nothing() {
    let profile = scratch_profile("switch-nothing");
    let stop = |_: u32, _: &Path| panic!("nothing runs");
    stop_owned(Owned { child: None, pid: Some(u32::MAX) }, &profile, &stop).expect("nothing to stop");
    stop_owned(Owned::default(), &profile, &stop).expect("nothing to stop");
    let _ = fs::remove_dir_all(&profile);
}

#[test]
fn the_snap_profile_is_known_before_the_first_launch_uses_it() {
    let dir = scratch_profile("snap-first");
    let wrapper = dir.join("chromium-wrapper");
    fs::write(&wrapper, b"#!/bin/sh\nexec /snap/bin/chromium \"$@\"\n").expect("a wrapper");
    let (chosen, profile) = chosen_and_profile(&OnceLock::new(), (Os::Linux, false), || Some(wrapper.clone()));
    assert_eq!(chosen.map(|c| c.exe), Some(wrapper));
    assert!(profile.ends_with("snap/chromium/common/cornercase-gpui-browser"));
    let _ = fs::remove_dir_all(&dir);
}
