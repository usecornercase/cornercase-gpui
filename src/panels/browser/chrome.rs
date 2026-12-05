use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{BufRead, BufReader, Read, Write as _};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use anyhow::{Context as _, Result, bail};
use parking_lot::Mutex;

use super::shell::{self, Step};
use super::socket::{self, Message};
use crate::desktop;
use crate::platform::{self, Os};

const PREFERRED_PORT: u16 = 9222;
const ACTIVE_PORT: &str = "DevToolsActivePort";
const OWNER: &str = "cornercase-owner";
const BROWSER_PID: &str = "cornercase-browser";
const LAUNCH_LOCK: &str = "cornercase-launch.lock";
const CHROME_VARIABLE: &str = "CORNERCASE_GPUI_CHROME";
const SHELL_PROGRAM: &str = "chrome-headless-shell";
const PORT_FILE: &str = "cornercase-port";
const SNAP_BIN: &str = "/snap/bin";
const SINGLETON_LOCK: &str = "SingletonLock";
const START_WAIT: Duration = Duration::from_secs(20);
const POLL: Duration = Duration::from_millis(100);
const LAST_WORDS: Duration = Duration::from_secs(1);
const STOP_WAIT: Duration = Duration::from_millis(1500);
const QUIT_LOCK_WAIT: Duration = Duration::from_secs(3);
const CLOSE_ANSWER: Duration = Duration::from_millis(500);
const LINE_MAX: u64 = 4096;
const CLOSE: &str = r#"{"id":1,"method":"Browser.close"}"#;

pub(crate) const NO_CHROME: &str = "No Chrome, Chromium, Edge or Brave was found";

const NAMES: &[&str] = &[
    "google-chrome-stable",
    "google-chrome",
    "chromium",
    "chromium-browser",
    "microsoft-edge-stable",
    "microsoft-edge",
    "brave-browser",
    "brave",
    "chrome",
    "chrome-headless-shell",
];

const WINDOWS_NAMES: &[&str] = &["chrome.exe", "brave.exe", "msedge.exe", "chrome-headless-shell.exe"];

const TESTING_APPS: &[&str] = &["Google Chrome for Testing"];

const EVERYDAY_APPS: &[&str] =
    &["Chromium", "Google Chrome", "Microsoft Edge", "Brave Browser", "Google Chrome Canary"];

const WINDOWS_ROOTS: &[&str] = &["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"];

const WINDOWS_APPS: &[&str] = &[
    "Google\\Chrome\\Application\\chrome.exe",
    "Chromium\\Application\\chrome.exe",
    "BraveSoftware\\Brave-Browser\\Application\\brave.exe",
    "Google\\Chrome Beta\\Application\\chrome.exe",
    "Google\\Chrome Dev\\Application\\chrome.exe",
    "Google\\Chrome SxS\\Application\\chrome.exe",
    "Microsoft\\Edge\\Application\\msedge.exe",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Endpoint {
    pub(crate) port: u16,
    pub(crate) url: String,
}

#[derive(Default)]
struct Owned {
    child: Option<Child>,
    pid: Option<u32>,
}

static OWNED: Mutex<Owned> = Mutex::new(Owned { child: None, pid: None });

#[derive(Clone)]
struct Chosen {
    exe: PathBuf,
    profile: PathBuf,
}

pub(crate) struct Started {
    pub(crate) endpoint: Endpoint,
    pub(crate) everyday: Option<String>,
    pub(crate) kept: bool,
    pub(crate) fallback: Option<String>,
}

static CHOSEN: OnceLock<Chosen> = OnceLock::new();

static DOWNLOAD_ERROR: Mutex<Option<String>> = Mutex::new(None);

struct Launch {
    exe: PathBuf,
    fallback: Option<String>,
}

#[derive(Default)]
struct Said {
    error: Option<String>,
    ended: bool,
}

fn pinned() -> bool {
    std::env::var_os(CHROME_VARIABLE).is_some()
}

pub(crate) fn find() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os(CHROME_VARIABLE) {
        return Some(PathBuf::from(path)).filter(|p| p.is_file());
    }
    let shell = own_shell(Os::CURRENT, &shell::root(&profile_for(None, Os::CURRENT)));
    let apps = candidates(Os::CURRENT, &home(), &|name| std::env::var_os(name));
    let on_path = || path_names(Os::CURRENT).iter().find_map(|name| desktop::on_path(name));
    pick(shell, &apps, &|path| path.is_file(), &on_path)
}

fn pick(
    shell: Option<PathBuf>,
    apps: &[PathBuf],
    is_file: &dyn Fn(&Path) -> bool,
    on_path: &dyn Fn() -> Option<PathBuf>,
) -> Option<PathBuf> {
    shell.or_else(|| apps.iter().find(|p| is_file(p)).cloned()).or_else(on_path)
}

fn own_shell(os: Os, root: &Path) -> Option<PathBuf> {
    if os != Os::Mac {
        return None;
    }
    let kept = shell::platform(os, std::env::consts::ARCH).and_then(|platform| shell::kept(root, platform));
    kept.map(|(_, path)| path).or_else(|| desktop::on_path(SHELL_PROGRAM))
}

fn everyday_name(os: Os, exe: &Path) -> Option<&'static str> {
    if os != Os::Mac {
        return None;
    }
    let named = |path: &Path| {
        EVERYDAY_APPS.iter().find(|app| path.ends_with(format!("{app}.app/Contents/MacOS/{app}"))).copied()
    };
    named(exe).or_else(|| fs::canonicalize(exe).ok().and_then(|real| named(&real)))
}

fn chosen_in(
    cell: &OnceLock<Chosen>,
    (os, pinned): (Os, bool),
    look: impl FnOnce() -> Option<PathBuf>,
) -> Option<Chosen> {
    if let Some(chosen) = cell.get() {
        return Some(chosen.clone());
    }
    let exe = look()?;
    let profile = profile_for(Some(&exe), os);
    let chosen = Chosen { exe, profile };
    if !pinned && everyday_name(os, &chosen.exe).is_some() {
        return Some(chosen);
    }
    Some(cell.get_or_init(|| chosen).clone())
}

fn home() -> PathBuf {
    desktop::home().unwrap_or_default()
}

pub(crate) fn path_names(os: Os) -> &'static [&'static str] {
    match os {
        Os::Windows => WINDOWS_NAMES,
        Os::Mac | Os::Linux => NAMES,
    }
}

pub(crate) fn candidates(os: Os, home: &Path, var: &dyn Fn(&str) -> Option<OsString>) -> Vec<PathBuf> {
    match os {
        Os::Mac => {
            let roots = [PathBuf::from("/Applications"), home.join("Applications")];
            let groups = [TESTING_APPS, EVERYDAY_APPS];
            let apps = groups
                .iter()
                .flat_map(|apps| roots.iter().flat_map(move |root| apps.iter().map(move |app| (root, app))));
            apps.map(|(root, app)| root.join(format!("{app}.app/Contents/MacOS/{app}"))).collect()
        }
        Os::Windows => {
            let roots: Vec<OsString> =
                WINDOWS_ROOTS.iter().filter_map(|name| var(name)).filter(|r| !r.is_empty()).collect();
            WINDOWS_APPS.iter().flat_map(|app| roots.iter().map(move |root| windows_join(root, app))).collect()
        }
        Os::Linux => Vec::new(),
    }
}

fn windows_join(root: &OsStr, rest: &str) -> PathBuf {
    let mut path = root.to_os_string();
    if !root.as_encoded_bytes().ends_with(b"\\") && !root.as_encoded_bytes().ends_with(b"/") {
        path.push("\\");
    }
    path.push(rest);
    PathBuf::from(path)
}

pub(crate) fn profile() -> PathBuf {
    profile_in(&CHOSEN)
}

fn profile_in(cell: &OnceLock<Chosen>) -> PathBuf {
    cell.get().map_or_else(|| profile_for(None, Os::CURRENT), |chosen| chosen.profile.clone())
}

fn profile_for(exe: Option<&Path>, os: Os) -> PathBuf {
    if let Some(dir) = std::env::var_os("CORNERCASE_GPUI_BROWSER_PROFILE") {
        return PathBuf::from(dir);
    }
    match exe.filter(|_| os == Os::Linux).and_then(snap_of) {
        Some(snap) => snap_profile(&home(), &snap),
        None => crate::prefs::app_dir().join("browser"),
    }
}

fn snap_profile(home: &Path, snap: &str) -> PathBuf {
    home.join("snap").join(snap).join("common/cornercase-gpui-browser")
}

fn snap_of(exe: &Path) -> Option<String> {
    let real = fs::canonicalize(exe).ok()?;
    let mut head = Vec::new();
    if let Ok(file) = fs::File::open(&real) {
        let _ = file.take(4096).read_to_end(&mut head);
    }
    let command = snap_command(exe, &real, &head)?;
    let link = fs::read_link(Path::new(SNAP_BIN).join(&command)).ok();
    snap_name(&command, link.as_deref())
}

fn snap_command(exe: &Path, real: &Path, head: &[u8]) -> Option<String> {
    if exe.starts_with(SNAP_BIN) || real.file_name().is_some_and(|name| name == "snap") {
        return exe.file_name()?.to_str().map(str::to_string);
    }
    let script = String::from_utf8_lossy(head.strip_prefix(b"#!")?);
    script.lines().find_map(runs_snap)
}

fn runs_snap(line: &str) -> Option<String> {
    let words: Vec<&str> = line.split_whitespace().map(|word| word.trim_matches(['"', '\''])).collect();
    let exec = words.iter().position(|word| *word == "exec");
    let program = exec.map_or(words.first(), |at| words.get(at + 1))?;
    let command = Path::new(program).strip_prefix(SNAP_BIN).ok()?.to_str()?;
    (!command.is_empty() && !command.contains('/')).then(|| command.to_string())
}

fn snap_name(command: &str, link: Option<&Path>) -> Option<String> {
    let alias = link.filter(|target| target.parent() == Some(Path::new(""))).and_then(Path::to_str);
    alias.unwrap_or(command).split('.').next().filter(|name| !name.is_empty()).map(str::to_string)
}

fn own_flags(os: Os) -> &'static [&'static str] {
    match os {
        Os::Mac => &["--use-mock-keychain"],
        Os::Linux => &["--password-store=basic"],
        Os::Windows => &["--enable-logging=stderr", "--log-level=2"],
    }
}

pub(crate) fn args(os: Os, profile: &Path, port: u16) -> Vec<OsString> {
    let mut user_data = OsString::from("--user-data-dir=");
    user_data.push(profile);
    let flags = [
        "--remote-debugging-address=127.0.0.1",
        "--no-first-run",
        "--no-default-browser-check",
        "--hide-crash-restore-bubble",
        "--disable-features=Translate,MediaRouter",
        "--force-color-profile=srgb",
        "--window-size=1280,800",
    ];
    let mut args = vec!["--headless".into(), user_data, format!("--remote-debugging-port={port}").into()];
    args.extend(flags.map(OsString::from));
    args.extend(own_flags(os).iter().map(OsString::from));
    args.push("--no-startup-window".into());
    args
}

pub(crate) fn active_port(text: &str) -> Option<Endpoint> {
    let mut lines = text.lines();
    let port: u16 = lines.next()?.trim().parse().ok().filter(|p| *p > 0)?;
    let path = lines.next()?.trim();
    path.starts_with('/').then(|| Endpoint { port, url: format!("ws://127.0.0.1:{port}{path}") })
}

pub(crate) fn attach_or_launch(step: &dyn Fn(Step)) -> Result<Started> {
    let pinned = pinned();
    let (cached, profile) = chosen_and_profile(&CHOSEN, (Os::CURRENT, pinned), find);
    fs::create_dir_all(&profile).with_context(|| format!("could not make {}", profile.display()))?;
    let (_one_at_a_time, chosen) = choose_alone(&profile, step, (Os::CURRENT, pinned), cached, find)?;
    if let Some((endpoint, pid)) = running(&profile) {
        adopt_if_orphan(&profile);
        let exe = running_exe(pid).or_else(|| chosen.map(|c| c.exe));
        return Ok(with_fallback(started(Os::CURRENT, endpoint, exe.as_deref(), (pinned, &profile))));
    }
    let download = || download_shell(step, &profile);
    let launch_with = to_launch(&CHOSEN, (Os::CURRENT, pinned), chosen, download)?;
    clear_stale_lock(&launch_with.exe, &profile);
    let endpoint = launch(&launch_with.exe, &profile)?;
    if let Some(version) = shell::launched(&shell::root(&profile), &launch_with.exe) {
        shell::sweep(&shell::root(&profile), &version);
    }
    let mut now = started(Os::CURRENT, endpoint, Some(&launch_with.exe), (pinned, &profile));
    now.fallback = launch_with.fallback;
    Ok(now)
}

fn chosen_and_profile(
    cell: &OnceLock<Chosen>,
    (os, pinned): (Os, bool),
    look: impl FnOnce() -> Option<PathBuf>,
) -> (Option<Chosen>, PathBuf) {
    let chosen = chosen_in(cell, (os, pinned), look);
    (chosen, profile_in(cell))
}

fn open_launch_lock(profile: &Path) -> std::io::Result<fs::File> {
    fs::OpenOptions::new().create(true).truncate(false).read(true).write(true).open(profile.join(LAUNCH_LOCK))
}

fn take_launch_lock(profile: &Path, step: &dyn Fn(Step)) -> Result<fs::File> {
    let file = open_launch_lock(profile).map_err(|e| lock_failed(profile, &e))?;
    let locked = match file.try_lock() {
        Ok(()) => Ok(()),
        Err(fs::TryLockError::WouldBlock) => {
            step(Step::Waiting);
            file.lock()
        }
        Err(fs::TryLockError::Error(e)) => Err(e),
    };
    locked.map(|()| file).map_err(|e| lock_failed(profile, &e))
}

fn lock_failed(profile: &Path, why: &std::io::Error) -> anyhow::Error {
    anyhow::anyhow!(
        "could not take the browser's launch lock in {}: {why}. CORNERCASE_GPUI_BROWSER_PROFILE can name a folder \
         on a disk that supports file locks",
        profile.display()
    )
}

fn lock_within(profile: &Path, wait: Duration) -> Option<fs::File> {
    let file = open_launch_lock(profile).ok()?;
    let started = Instant::now();
    loop {
        match file.try_lock() {
            Ok(()) => return Some(file),
            Err(fs::TryLockError::WouldBlock) if started.elapsed() < wait => std::thread::sleep(POLL),
            Err(_) => return None,
        }
    }
}

fn choose_alone(
    profile: &Path,
    step: &dyn Fn(Step),
    (os, pinned): (Os, bool),
    cached: Option<Chosen>,
    look: impl FnOnce() -> Option<PathBuf>,
) -> Result<(fs::File, Option<Chosen>)> {
    let held = take_launch_lock(profile, step)?;
    Ok((held, reselect(os, pinned, cached, profile, look)))
}

fn while_alone<T>(profile: &Path, then: impl FnOnce() -> T) -> Result<T> {
    let _alone = take_launch_lock(profile, &|_| {})?;
    Ok(then())
}

fn reselect(
    os: Os,
    pinned: bool,
    chosen: Option<Chosen>,
    profile: &Path,
    look: impl FnOnce() -> Option<PathBuf>,
) -> Option<Chosen> {
    let own = |exe: PathBuf| Chosen { exe, profile: profile.to_path_buf() };
    let shell = if pinned { None } else { own_shell(os, &shell::root(profile)) };
    shell.map(own).or_else(|| chosen.filter(|c| c.exe.is_file())).or_else(|| look().map(own))
}

fn clear_stale_lock(exe: &Path, profile: &Path) {
    if exe.file_name().is_some_and(|name| name == SHELL_PROGRAM) {
        let _ = fs::remove_file(profile.join(SINGLETON_LOCK));
    }
}

fn with_fallback(mut started: Started) -> Started {
    started.fallback = started.everyday.as_ref().and_then(|_| DOWNLOAD_ERROR.lock().clone());
    started
}

fn started(os: Os, endpoint: Endpoint, exe: Option<&Path>, (pinned, profile): (bool, &Path)) -> Started {
    let everyday = exe.filter(|_| !pinned).and_then(|exe| everyday_name(os, exe));
    let kept = !pinned && exe.is_some_and(|exe| exe.starts_with(shell::root(profile)));
    Started { endpoint, everyday: everyday.map(str::to_string), kept, fallback: None }
}

fn wants_shell(os: Os, chosen: Option<&Chosen>, pinned: bool) -> bool {
    let everyday = chosen.is_none_or(|c| everyday_name(os, &c.exe).is_some());
    os == Os::Mac && !pinned && everyday
}

fn to_launch(
    cell: &OnceLock<Chosen>,
    (os, pinned): (Os, bool),
    chosen: Option<Chosen>,
    download: impl FnOnce() -> Result<PathBuf>,
) -> Result<Launch> {
    if !wants_shell(os, chosen.as_ref(), pinned) {
        return Ok(Launch { exe: chosen.context(NO_CHROME)?.exe, fallback: None });
    }
    match download() {
        Ok(exe) => {
            let _ = chosen_in(cell, (os, pinned), || Some(exe.clone()));
            Ok(Launch { exe, fallback: None })
        }
        Err(e) => match chosen {
            Some(chosen) => Ok(Launch { exe: chosen.exe, fallback: Some(format!("{e:#}")) }),
            None => bail!("{NO_CHROME}, and {}", shell::failure(&format!("{e:#}"))),
        },
    }
}

fn download_shell(step: &dyn Fn(Step), profile: &Path) -> Result<PathBuf> {
    if let Some(earlier) = DOWNLOAD_ERROR.lock().clone() {
        bail!("{earlier}");
    }
    let platform = shell::here().context("this machine has no headless shell to download")?;
    let got = shell::fetch(&shell::root(profile), platform, step);
    if let Err(e) = &got {
        *DOWNLOAD_ERROR.lock() = Some(format!("{e:#}"));
    }
    got
}

pub(crate) fn retry_download() {
    *DOWNLOAD_ERROR.lock() = None;
}

pub(crate) fn switch_to_shell() -> Result<()> {
    let profile = profile();
    let root = shell::root(&profile);
    let platform = shell::here().context("Chrome's headless shell is only used on a Mac")?;
    retry_download();
    if shell::kept(&root, platform).is_none() {
        download_shell(&|_| {}, &profile).map_err(|e| anyhow::anyhow!(shell::failure(&format!("{e:#}"))))?;
    }
    while_alone(&profile, || stop_profile_browser(&profile))?
}

fn stop_profile_browser(profile: &Path) -> Result<()> {
    stop_owned(std::mem::take(&mut *OWNED.lock()), profile, &stop_and_wait)
}

fn still_there(mut owned: Owned) -> Owned {
    let exited = owned.child.as_mut().is_some_and(|child| child.try_wait().ok().flatten().is_some());
    let gone = owned.child.is_none() && owned.pid.is_some_and(|pid| !alive(pid));
    if exited || gone { Owned::default() } else { owned }
}

fn stop_owned(owned: Owned, profile: &Path, stop: &dyn Fn(u32, &Path) -> bool) -> Result<()> {
    let owned = still_there(owned);
    match (owned.child, owned.pid) {
        (Some(child), Some(pid)) => {
            end(child, pid, profile);
            forget(profile, Some(pid));
        }
        (None, Some(pid)) => stop_adopted(pid, profile, stop)?,
        _ => {}
    }
    let Some(serving) = browser_pid(profile).filter(|pid| alive(*pid)) else {
        forget(profile, None);
        return Ok(());
    };
    stop_adopted(serving, profile, stop)
}

fn stop_adopted(pid: u32, profile: &Path, stop: &dyn Fn(u32, &Path) -> bool) -> Result<()> {
    if stop(pid, profile) {
        forget(profile, Some(pid));
        return Ok(());
    }
    *OWNED.lock() = Owned { child: None, pid: Some(pid) };
    bail!("the browser of the panel's profile did not stop, so it was left running")
}

fn stop_and_wait(pid: u32, profile: &Path) -> bool {
    if !ask_to_stop(Os::CURRENT, pid, profile) {
        return false;
    }
    let started = Instant::now();
    while alive(pid) && started.elapsed() < STOP_WAIT {
        std::thread::sleep(POLL);
    }
    !alive(pid)
}

fn forget(profile: &Path, stopped: Option<u32>) {
    drop_record(&profile.join(OWNER), Some(std::process::id()));
    drop_record(&profile.join(BROWSER_PID), stopped);
}

fn drop_record(path: &Path, stopped: Option<u32>) {
    let named = fs::read_to_string(path).ok().and_then(|text| text.trim().parse::<u32>().ok());
    if named.is_none_or(|named| Some(named) == stopped || !alive(named)) {
        let _ = fs::remove_file(path);
    }
}

fn known_port(profile: &Path) -> Option<u16> {
    let read = |name: &str| fs::read_to_string(profile.join(name)).ok();
    read(ACTIVE_PORT)
        .and_then(|text| active_port(&text).map(|e| e.port))
        .or_else(|| read(PORT_FILE).and_then(|text| text.trim().parse().ok()))
}

fn running(profile: &Path) -> Option<(Endpoint, u32)> {
    let pid = browser_pid(profile).filter(|pid| alive(*pid))?;
    answering(profile).map(|endpoint| (endpoint, pid))
}

#[cfg(target_os = "macos")]
fn running_exe(pid: u32) -> Option<PathBuf> {
    let mut buffer = vec![0u8; usize::try_from(libc::PROC_PIDPATHINFO_MAXSIZE).ok()?];
    let size = u32::try_from(buffer.len()).ok()?;
    let length = unsafe { libc::proc_pidpath(libc::c_int::try_from(pid).ok()?, buffer.as_mut_ptr().cast(), size) };
    buffer.truncate(usize::try_from(length).ok().filter(|length| *length > 0)?);
    String::from_utf8(buffer).ok().map(PathBuf::from)
}

#[cfg(not(target_os = "macos"))]
fn running_exe(_pid: u32) -> Option<PathBuf> {
    None
}

fn answering(profile: &Path) -> Option<Endpoint> {
    let endpoint = version(known_port(profile)?)?;
    let _ = fs::write(profile.join(PORT_FILE), endpoint.port.to_string());
    Some(endpoint)
}

pub(super) fn version(port: u16) -> Option<Endpoint> {
    let at = SocketAddr::from(([127, 0, 0, 1], port));
    let mut stream = TcpStream::connect_timeout(&at, Duration::from_millis(400)).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(2))).ok()?;
    stream.write_all(b"GET /json/version HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n").ok()?;
    browser_url(&read_response(&mut BufReader::new(stream))?, port)
}

fn read_response(reader: &mut impl BufRead) -> Option<String> {
    let mut length = 0usize;
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).ok().filter(|n| *n > 0)?;
        if line.trim().is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':')
            && name.trim().eq_ignore_ascii_case("content-length")
        {
            length = value.trim().parse().ok()?;
        }
    }
    let mut body = vec![0u8; length.min(1 << 20)];
    reader.read_exact(&mut body).ok()?;
    String::from_utf8(body).ok()
}

pub(crate) fn browser_url(response: &str, port: u16) -> Option<Endpoint> {
    let body = response.split_once("\r\n\r\n").map_or(response, |(_, body)| body);
    let value: serde_json::Value = serde_json::from_str(body).ok()?;
    let url = value["webSocketDebuggerUrl"].as_str()?;
    let path = &url[url.find("/devtools/")?..];
    Some(Endpoint { port, url: format!("ws://127.0.0.1:{port}{path}") })
}

fn launch(exe: &Path, profile: &Path) -> Result<Endpoint> {
    let _ = fs::remove_file(profile.join(ACTIVE_PORT));
    let port = if free(PREFERRED_PORT) { PREFERRED_PORT } else { 0 };
    let _ = fs::write(profile.join(PORT_FILE), port.to_string());
    let mut child = platform::command(exe)
        .args(args(Os::CURRENT, profile, port))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("could not start {}", exe.display()))?;
    let said = Arc::new(Mutex::new(Said::default()));
    if let Some(stderr) = child.stderr.take() {
        let said = said.clone();
        std::thread::spawn(move || keep_errors(stderr, &said));
    }
    let _ = fs::write(profile.join(OWNER), std::process::id().to_string());
    let pid = child.id();
    let _ = fs::write(profile.join(BROWSER_PID), pid.to_string());
    *OWNED.lock() = Owned { child: Some(child), pid: Some(pid) };
    wait_for_port(profile, &said)
}

fn keep_errors(stderr: impl Read, said: &Mutex<Said>) {
    let mut reader = BufReader::new(stderr);
    let mut line = Vec::new();
    while (&mut reader).take(LINE_MAX).read_until(b'\n', &mut line).is_ok_and(|read| read > 0) {
        if let Some(error) = error_in(&String::from_utf8_lossy(&line)) {
            said.lock().error = Some(error);
        }
        line.clear();
    }
    said.lock().ended = true;
}

fn error_in(line: &str) -> Option<String> {
    let (head, text) = line.strip_prefix('[')?.split_once("] ")?;
    (head.contains(":ERROR:") || head.contains(":FATAL:")).then(|| text.trim().chars().take(500).collect())
}

fn last_words(said: &Mutex<Said>) -> Option<String> {
    let started = Instant::now();
    while !said.lock().ended && started.elapsed() < LAST_WORDS {
        std::thread::sleep(POLL);
    }
    said.lock().error.clone()
}

fn free(port: u16) -> bool {
    TcpListener::bind(("127.0.0.1", port)).is_ok()
}

fn wait_for_port(profile: &Path, said: &Mutex<Said>) -> Result<Endpoint> {
    let started = Instant::now();
    while started.elapsed() < START_WAIT {
        if let Some(endpoint) = answering(profile) {
            return ours(endpoint);
        }
        let ended = OWNED.lock().child.as_mut().and_then(|c| c.try_wait().ok().flatten());
        if let Some(status) = ended {
            match last_words(said) {
                Some(error) => bail!("the browser stopped as it started ({status}): {error}"),
                None => bail!("the browser stopped as it started ({status})"),
            }
        }
        std::thread::sleep(POLL);
    }
    bail!("the browser did not open its DevTools port within {} s", START_WAIT.as_secs())
}

fn ours(endpoint: Endpoint) -> Result<Endpoint> {
    if serves(Os::CURRENT, OWNED.lock().pid, endpoint.port) {
        return Ok(endpoint);
    }
    bail!("port {} answers for another program, not the browser this window started", endpoint.port)
}

fn serves(os: Os, pid: Option<u32>, port: u16) -> bool {
    os != Os::Windows || pid.is_some_and(|pid| port_owner(port) == Some(pid))
}

#[cfg(windows)]
fn port_owner(port: u16) -> Option<u32> {
    super::win32::listening_pid(port)
}

#[cfg(not(windows))]
fn port_owner(_port: u16) -> Option<u32> {
    None
}

fn adopt_if_orphan(profile: &Path) {
    let owner = fs::read_to_string(profile.join(OWNER)).ok().and_then(|text| text.trim().parse::<u32>().ok());
    if owner.is_some_and(alive) {
        return;
    }
    let Some(pid) = browser_pid(profile).filter(|pid| alive(*pid)) else { return };
    let _ = fs::write(profile.join(OWNER), std::process::id().to_string());
    *OWNED.lock() = Owned { child: None, pid: Some(pid) };
}

pub(crate) fn lock_pid(target: &str) -> Option<u32> {
    target.rsplit_once('-').and_then(|(_, pid)| pid.parse().ok())
}

fn browser_pid(profile: &Path) -> Option<u32> {
    let own = match Os::CURRENT {
        Os::Windows => singleton_window(profile),
        Os::Mac | Os::Linux => {
            let link = fs::read_link(profile.join(SINGLETON_LOCK)).ok();
            link.and_then(|link| lock_pid(&link.to_string_lossy()))
        }
    };
    let written = fs::read_to_string(profile.join(BROWSER_PID)).ok().and_then(|text| text.trim().parse().ok());
    own.filter(|pid| alive(*pid)).or(written).or(own)
}

#[cfg(windows)]
fn singleton_window(profile: &Path) -> Option<u32> {
    super::win32::singleton_pid(profile)
}

#[cfg(not(windows))]
fn singleton_window(_profile: &Path) -> Option<u32> {
    None
}

#[cfg(unix)]
fn alive(pid: u32) -> bool {
    libc::pid_t::try_from(pid).is_ok_and(|pid| unsafe { libc::kill(pid, 0) } == 0)
}

#[cfg(windows)]
fn alive(pid: u32) -> bool {
    super::win32::alive(pid)
}

#[cfg(unix)]
fn terminate(pid: u32) {
    if let Ok(pid) = libc::pid_t::try_from(pid) {
        unsafe { libc::kill(pid, libc::SIGTERM) };
    }
}

#[cfg(not(unix))]
fn terminate(_pid: u32) {}

fn ask_to_stop(os: Os, pid: u32, profile: &Path) -> bool {
    match os {
        Os::Windows => {
            known_port(profile).filter(|port| serves(os, Some(pid), *port)).and_then(close_through_devtools).is_some()
        }
        Os::Mac | Os::Linux => {
            terminate(pid);
            true
        }
    }
}

fn close_through_devtools(port: u16) -> Option<()> {
    let endpoint = version(port)?;
    let (mut writer, mut reader) = socket::connect(&endpoint.url).ok()?;
    reader.wait_at_most(CLOSE_ANSWER).ok()?;
    writer.text(CLOSE).ok()?;
    matches!(reader.message(), Ok(Message::Text(_))).then_some(())
}

pub(crate) fn quit() {
    let owned = std::mem::take(&mut *OWNED.lock());
    let profile = profile();
    let Some(pid) = owned.pid else { return };
    stop_and_forget(&profile, pid, QUIT_LOCK_WAIT, || match owned.child {
        Some(child) => {
            end(child, pid, &profile);
            true
        }
        None => stop_and_wait(pid, &profile),
    });
}

fn stop_and_forget(profile: &Path, stopped: u32, wait: Duration, stop: impl FnOnce() -> bool) {
    let alone = lock_within(profile, wait);
    let gone = stop();
    if alone.is_some() && gone {
        forget(profile, Some(stopped));
    }
}

fn end(mut child: Child, pid: u32, profile: &Path) {
    if ask_to_stop(Os::CURRENT, pid, profile) && exits_within(&mut child, STOP_WAIT) {
        return;
    }
    let _ = child.kill();
    let _ = child.wait();
}

fn exits_within(child: &mut Child, limit: Duration) -> bool {
    let started = Instant::now();
    while started.elapsed() < limit {
        if child.try_wait().ok().flatten().is_some() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    false
}

#[cfg(test)]
mod tests;
