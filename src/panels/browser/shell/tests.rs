use std::time::SystemTime;

use serde_json::Value;

use super::*;
use crate::test_util::fixture;

fn answer() -> Value {
    serde_json::from_str(fixture!("browser/chrome-for-testing.json")).expect("the fixture is JSON")
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cornercase-gpui-shell-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("a folder");
    dir
}

fn install_fake(root: &Path, version: &str, platform: &str) {
    let program = binary(root, version, platform);
    fs::create_dir_all(program.parent().expect("its folder")).expect("folders");
    fs::write(program, b"").expect("a program");
}

fn names(root: &Path) -> Vec<String> {
    let found = fs::read_dir(root).expect("the root").flatten();
    let mut found: Vec<String> = found.map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    found.sort();
    found
}

#[test]
fn the_stable_headless_shell_is_read_from_chrome_for_testing_s_answer() {
    let release = stable(&answer(), "mac-arm64").expect("a stable release");
    assert_eq!(release.version, "158.0.8127.107");
    let url = "https://storage.googleapis.com/chrome-for-testing-public/158.0.8127.107/mac-arm64/";
    assert_eq!(release.url, format!("{url}chrome-headless-shell-mac-arm64.zip"));
}

#[test]
fn a_platform_without_a_headless_shell_has_no_download() {
    assert_eq!(stable(&answer(), "mac-riscv"), None);
    let mut beta = answer();
    beta["channels"]["Stable"] = beta["channels"]["Beta"].clone();
    assert_eq!(stable(&beta, "mac-x64"), None);
    assert!(stable(&beta, "mac-arm64").is_some());
}

#[test]
fn the_download_is_always_on_google_s_storage_whatever_the_answer_says() {
    let mut elsewhere = answer();
    elsewhere["channels"]["Stable"]["downloads"]["chrome-headless-shell"][2]["url"] =
        "https://example.com/x.zip".into();
    let release = stable(&elsewhere, "mac-arm64").expect("a release");
    assert!(release.url.starts_with("https://storage.googleapis.com/chrome-for-testing-public/158.0.8127.107/"));
    let mut odd = answer();
    odd["channels"]["Stable"]["version"] = "../../158.0.1.2".into();
    assert_eq!(stable(&odd, "mac-arm64"), None);
}

fn release(version: &str) -> Release {
    Release { version: version.to_string(), url: String::new() }
}

#[test]
fn a_version_already_there_is_used_and_one_that_did_not_run_is_not_downloaded_again() {
    let root = scratch("plan");
    let here = release("158.0.1.2");
    assert_eq!(plan(&root, "mac-arm64", &here).expect("nothing wrong"), None);
    install_fake(&root, "158.0.1.2", "mac-arm64");
    assert_eq!(plan(&root, "mac-arm64", &here).expect("it is there"), Some(binary(&root, "158.0.1.2", "mac-arm64")));
    fs::write(unusable(&root, "159.0.1.1"), b"").expect("a mark");
    let marked = plan(&root, "mac-arm64", &release("159.0.1.1")).expect_err("it did not run");
    assert!(unusable_text(&format!("{marked:#}")));
    assert_eq!(plan(&root, "mac-arm64", &release("160.0.1.1")).expect("a newer one is tried"), None);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn an_apple_silicon_mac_takes_the_arm64_build_and_an_intel_mac_the_x64_one() {
    assert_eq!(platform(Os::Mac, "aarch64"), Some("mac-arm64"));
    assert_eq!(platform(Os::Mac, "x86_64"), Some("mac-x64"));
    assert_eq!(platform(Os::Mac, "riscv64"), None);
    assert_eq!(platform(Os::Linux, "x86_64"), None);
    assert_eq!(platform(Os::Windows, "x86_64"), None);
}

#[test]
fn versions_compare_by_number_not_by_text() {
    assert!(version_key("158.0.10.1") > version_key("158.0.9.1"));
    assert_eq!(newest(["158.0.9.1".to_string(), "158.0.10.1".to_string()]), Some("158.0.10.1".to_string()));
    assert_eq!(version_key("158.0.9"), None);
    assert_eq!(version_key("158.0.9.1.2"), None);
    assert_eq!(version_key("158.0.x.1"), None);
}

#[test]
fn the_newest_version_whose_program_is_there_is_the_one_used() {
    let root = scratch("kept");
    install_fake(&root, "157.0.1.1", "mac-arm64");
    install_fake(&root, "158.0.2.1", "mac-arm64");
    fs::create_dir_all(root.join("159.0.1.1")).expect("an unfinished version");
    fs::create_dir_all(root.join(".unpack-1")).expect("an unpacking");
    let (version, path) = kept(&root, "mac-arm64").expect("a kept shell");
    assert_eq!(version, "158.0.2.1");
    assert_eq!(path, binary(&root, "158.0.2.1", "mac-arm64"));
    assert_eq!(kept(&root, "mac-x64"), None);
    assert_eq!(kept(&root.join("none"), "mac-arm64"), None);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn the_shell_is_kept_beside_the_browser_profile() {
    assert_eq!(root(Path::new("/tmp/check/browser")), Path::new("/tmp/check/chrome-headless-shell"));
    assert_eq!(
        binary(Path::new("/r"), "158.0.1.2", "mac-arm64"),
        Path::new("/r/158.0.1.2/chrome-headless-shell-mac-arm64/chrome-headless-shell")
    );
}

#[test]
fn a_program_is_known_by_the_version_it_was_launched_from() {
    let root = Path::new("/r");
    assert_eq!(launched(root, &binary(root, "158.0.1.2", "mac-arm64")).as_deref(), Some("158.0.1.2"));
    assert_eq!(launched(root, Path::new("/Applications/Chromium.app/Contents/MacOS/Chromium")), None);
    assert_eq!(launched(root, Path::new("/r/not-a-version/x")), None);
}

#[test]
fn older_versions_are_swept_but_not_the_one_launched_a_newer_one_or_a_fresh_partial_download() {
    let root = scratch("sweep");
    for version in ["157.0.1.1", "158.0.2.1", "159.0.1.1"] {
        install_fake(&root, version, "mac-arm64");
    }
    fs::create_dir_all(root.join(".unpack-2")).expect("a running unpacking");
    fs::write(root.join(".download-2.zip"), b"x").expect("a running download");
    fs::write(root.join("notes.txt"), b"x").expect("a file of the person's");
    sweep(&root, "158.0.2.1");
    assert_eq!(names(&root), [".download-2.zip", ".unpack-2", "158.0.2.1", "159.0.1.1", "notes.txt"]);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_partial_download_goes_only_once_it_is_an_hour_old() {
    let now = SystemTime::now();
    let keep = [158, 0, 2, 1];
    let ago = |hours: u64| Some(now - Duration::from_hours(hours));
    assert!(goes(".unpack-1", ago(2), now, keep));
    assert!(goes(".download-1.zip", ago(2), now, keep));
    assert!(!goes(".unpack-1", ago(0), now, keep));
    assert!(!goes(".download-1.zip", None, now, keep));
    assert!(!goes("158.0.2.1", ago(100), now, keep));
    assert!(goes(".unusable-157.0.1.1", None, now, keep));
    assert!(!goes(".unusable-158.0.2.1", None, now, keep));
}

#[test]
fn a_download_counts_only_when_its_program_prints_its_version() {
    let said = vec!["Google Chrome for Testing 158.0.8127.107".to_string()];
    assert!(printed(&said, "158.0.8127.107"));
    assert!(!printed(&said, "157.0.1.1"));
    assert!(!printed(&[], "158.0.8127.107"));
}

#[test]
fn both_mac_architectures_of_a_version_can_be_kept_side_by_side() {
    let root = scratch("both");
    install_fake(&root, "158.0.1.2", "mac-x64");
    let unpacked = root.join(".unpack-1");
    let program = unpacked.join("chrome-headless-shell-mac-arm64/chrome-headless-shell");
    fs::create_dir_all(program.parent().expect("its folder")).expect("folders");
    fs::write(&program, b"").expect("a program");
    let placed = place(&root, "mac-arm64", "158.0.1.2", &unpacked).expect("placed");
    assert_eq!(placed, binary(&root, "158.0.1.2", "mac-arm64"));
    assert!(placed.is_file());
    assert!(binary(&root, "158.0.1.2", "mac-x64").is_file());
    let _ = fs::remove_dir_all(&root);
}
