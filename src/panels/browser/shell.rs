use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use anyhow::{Context as _, Result, bail};
use parking_lot::Mutex;
use serde_json::Value;

use crate::platform::probe::{lines_within, run_tool};
use crate::platform::{self, Os};
use crate::self_update::fetch::{self, ARCHIVE_LIMIT, NOTES_LIMIT, NOTES_WAIT};

pub(crate) const VERSIONS_URL: &str =
    "https://googlechromelabs.github.io/chrome-for-testing/last-known-good-versions-with-downloads.json";

pub(crate) const DOWNLOAD_FAILED: &str = "Chrome's headless shell could not be downloaded";
pub(crate) const UNUSABLE: &str = "does not run on this Mac";
const STORAGE: &str = "https://storage.googleapis.com/chrome-for-testing-public";
const UNUSABLE_PREFIX: &str = ".unusable-";
const DITTO: &str = "/usr/bin/ditto";
const PROGRAM: &str = "chrome-headless-shell";
const FOLDER: &str = "chrome-headless-shell";
const DOWNLOAD_PREFIX: &str = ".download-";
const UNPACK_PREFIX: &str = ".unpack-";
const VERSION_WAIT: Duration = Duration::from_secs(30);

static INSTALLING: Mutex<()> = Mutex::new(());
const STALE: Duration = Duration::from_hours(1);

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Release {
    pub(crate) version: String,
    url: String,
}

pub(crate) enum Step {
    Waiting,
    Downloading(String),
}

pub(crate) fn unusable_text(text: &str) -> bool {
    text.contains(UNUSABLE)
}

pub(crate) fn failure(text: &str) -> String {
    if unusable_text(text) { text.to_string() } else { format!("{DOWNLOAD_FAILED}: {text}") }
}

pub(crate) fn platform(os: Os, arch: &str) -> Option<&'static str> {
    match (os, arch) {
        (Os::Mac, "aarch64") => Some("mac-arm64"),
        (Os::Mac, "x86_64") => Some("mac-x64"),
        _ => None,
    }
}

pub(crate) fn here() -> Option<&'static str> {
    platform(Os::CURRENT, std::env::consts::ARCH)
}

pub(crate) fn root(profile: &Path) -> PathBuf {
    let beside = profile.parent().map_or_else(crate::prefs::app_dir, Path::to_path_buf);
    beside.join(FOLDER)
}

pub(crate) fn binary(root: &Path, version: &str, platform: &str) -> PathBuf {
    root.join(version).join(format!("{PROGRAM}-{platform}")).join(PROGRAM)
}

pub(crate) fn version_key(version: &str) -> Option<[u32; 4]> {
    let mut parts = version.split('.');
    let mut key = [0; 4];
    for number in &mut key {
        let part = parts.next().filter(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))?;
        *number = part.parse().ok()?;
    }
    parts.next().is_none().then_some(key)
}

pub(crate) fn newest(names: impl IntoIterator<Item = String>) -> Option<String> {
    names.into_iter().filter_map(|name| Some((version_key(&name)?, name))).max().map(|(_, name)| name)
}

pub(crate) fn stable(answer: &Value, platform: &str) -> Option<Release> {
    let stable = &answer["channels"]["Stable"];
    let version = stable["version"].as_str().filter(|v| version_key(v).is_some())?;
    let downloads = stable["downloads"][PROGRAM].as_array()?;
    downloads.iter().find(|d| d["platform"] == platform)?;
    let url = format!("{STORAGE}/{version}/{platform}/{PROGRAM}-{platform}.zip");
    Some(Release { version: version.to_string(), url })
}

pub(crate) fn printed(lines: &[String], version: &str) -> bool {
    lines.iter().any(|line| line.contains(version))
}

pub(crate) fn kept(root: &Path, platform: &str) -> Option<(String, PathBuf)> {
    let names = fs::read_dir(root).ok()?.flatten().filter_map(|e| e.file_name().into_string().ok());
    let version = newest(names.filter(|name| binary(root, name, platform).is_file()))?;
    let path = binary(root, &version, platform);
    Some((version, path))
}

pub(crate) fn launched(root: &Path, exe: &Path) -> Option<String> {
    let first = exe.strip_prefix(root).ok()?.components().next()?;
    first.as_os_str().to_str().filter(|name| version_key(name).is_some()).map(str::to_string)
}

fn latest(platform: &str) -> Result<Release> {
    let body = fetch::download(VERSIONS_URL, NOTES_LIMIT, true, Some(NOTES_WAIT))?;
    let answer: Value = serde_json::from_slice(&body).context("Chrome for Testing's answer is not JSON")?;
    match stable(&answer, platform) {
        Some(release) => Ok(release),
        None => bail!("Chrome for Testing has no headless shell for {platform}"),
    }
}

pub(crate) fn newer(root: &Path, platform: &str) -> Result<Option<Release>> {
    let release = latest(platform)?;
    let current = kept(root, platform).and_then(|(version, _)| version_key(&version));
    let newer = current.is_none_or(|current| version_key(&release.version) > Some(current));
    Ok((newer && !unusable(root, &release.version).exists()).then_some(release))
}

pub(crate) fn fetch(root: &Path, platform: &str, step: &dyn Fn(Step)) -> Result<PathBuf> {
    let release = latest(platform)?;
    if let Some(ready) = plan(root, platform, &release)? {
        return Ok(ready);
    }
    step(Step::Downloading(release.version.clone()));
    install(root, platform, &release)
}

fn plan(root: &Path, platform: &str, release: &Release) -> Result<Option<PathBuf>> {
    let ready = binary(root, &release.version, platform);
    if ready.is_file() {
        return Ok(Some(ready));
    }
    if unusable(root, &release.version).exists() {
        bail!("Chrome's headless shell {} {UNUSABLE}: it did not run the last time", release.version);
    }
    Ok(None)
}

pub(crate) fn install(root: &Path, platform: &str, release: &Release) -> Result<PathBuf> {
    let _alone = INSTALLING.lock();
    if let Some(ready) = plan(root, platform, release)? {
        return Ok(ready);
    }
    fs::create_dir_all(root).with_context(|| format!("could not make {}", root.display()))?;
    let placed = unpacked(root, platform, release);
    let _ = fs::remove_file(archive_of(root));
    let _ = fs::remove_dir_all(unpack_of(root));
    placed
}

fn unusable(root: &Path, version: &str) -> PathBuf {
    root.join(format!("{UNUSABLE_PREFIX}{version}"))
}

fn archive_of(root: &Path) -> PathBuf {
    root.join(format!("{DOWNLOAD_PREFIX}{}.zip", std::process::id()))
}

fn unpack_of(root: &Path) -> PathBuf {
    root.join(format!("{UNPACK_PREFIX}{}", std::process::id()))
}

fn unpacked(root: &Path, platform: &str, release: &Release) -> Result<PathBuf> {
    let archive = archive_of(root);
    let into = unpack_of(root);
    let bytes = fetch::download(&release.url, ARCHIVE_LIMIT, true, None)?;
    fs::write(&archive, bytes).context("could not save the download")?;
    let _ = fs::remove_dir_all(&into);
    let args: Vec<OsString> = vec!["-x".into(), "-k".into(), archive.into(), into.clone().into()];
    run_tool(Path::new(DITTO), &args, "ditto could not unpack the download")?;
    let program = into.join(format!("{PROGRAM}-{platform}")).join(PROGRAM);
    if let Err(e) = runs(&program, &release.version) {
        let _ = fs::write(unusable(root, &release.version), b"");
        return Err(e);
    }
    place(root, platform, &release.version, &into)
}

fn runs(program: &Path, version: &str) -> Result<()> {
    let mut command = platform::command(program);
    let lines = lines_within(command.arg("--version"), VERSION_WAIT, |lines| !lines.is_empty())
        .map_err(|why| anyhow::anyhow!("Chrome's headless shell {version} {UNUSABLE}: {why}"))?;
    if printed(&lines, version) {
        return Ok(());
    }
    bail!("Chrome's headless shell {version} {UNUSABLE}: it did not print its version")
}

fn place(root: &Path, platform: &str, version: &str, unpacked: &Path) -> Result<PathBuf> {
    let at = binary(root, version, platform);
    let folder = format!("{PROGRAM}-{platform}");
    fs::create_dir_all(root.join(version)).context("could not make the version's folder")?;
    match fs::rename(unpacked.join(&folder), root.join(version).join(&folder)) {
        Ok(()) => Ok(at),
        Err(_) if at.is_file() => Ok(at),
        Err(e) => Err(e).context("could not put the downloaded browser in place"),
    }
}

pub(crate) fn sweep(root: &Path, keep: &str) {
    let Some(keep) = version_key(keep) else { return };
    let Ok(entries) = fs::read_dir(root) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let modified = entry.metadata().and_then(|m| m.modified()).ok();
        if goes(&name, modified, SystemTime::now(), keep) {
            let _ = fs::remove_dir_all(entry.path()).or_else(|_| fs::remove_file(entry.path()));
        }
    }
}

fn goes(name: &str, modified: Option<SystemTime>, now: SystemTime, keep: [u32; 4]) -> bool {
    if name.starts_with(DOWNLOAD_PREFIX) || name.starts_with(UNPACK_PREFIX) {
        let age = modified.and_then(|at| now.duration_since(at).ok());
        return age.is_some_and(|age| age > STALE);
    }
    let version = name.strip_prefix(UNUSABLE_PREFIX).unwrap_or(name);
    version_key(version).is_some_and(|key| key < keep)
}

#[cfg(test)]
mod tests;
