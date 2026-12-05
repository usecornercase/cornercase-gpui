use std::ffi::OsString;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context as _, Result, bail};

use crate::platform;

const OUTPUT_BUDGET: u64 = 256 * 1024;
const POLL: Duration = Duration::from_millis(10);

pub(crate) fn run_tool(program: &Path, args: &[OsString], failed: &str) -> Result<()> {
    let name = program.file_name().unwrap_or(program.as_os_str()).to_string_lossy();
    let out = platform::command(program).args(args).output().with_context(|| format!("could not run {name}"))?;
    if out.status.success() {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&out.stderr);
    bail!("{failed}: {}", said.trim().lines().last().unwrap_or("it failed"))
}

pub(crate) fn lines_within(
    cmd: &mut Command,
    limit: Duration,
    done: fn(&[String]) -> bool,
) -> Result<Vec<String>, String> {
    let deadline = Instant::now() + limit;
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    let mut child = cmd.spawn().map_err(|e| e.to_string())?;
    let (tx, rx) = mpsc::channel();
    if let Some(stdout) = child.stdout.take() {
        thread::spawn(move || forward(stdout.take(OUTPUT_BUDGET), &tx));
    }
    let lines = gather(&rx, deadline, done);
    let status = if lines.is_empty() { exited_by(&mut child, deadline) } else { None };
    let _ = child.kill();
    let _ = child.wait();
    silence(lines, status, limit)
}

fn exited_by(child: &mut Child, deadline: Instant) -> Option<ExitStatus> {
    loop {
        if let Ok(Some(status)) = child.try_wait() {
            return Some(status);
        }
        if Instant::now() >= deadline {
            return None;
        }
        thread::sleep(POLL);
    }
}

fn silence(lines: Vec<String>, status: Option<ExitStatus>, limit: Duration) -> Result<Vec<String>, String> {
    if !lines.is_empty() {
        return Ok(lines);
    }
    match status {
        Some(status) if !status.success() => Err(format!("it exited with {status} and printed nothing")),
        Some(_) => Ok(lines),
        None => Err(format!("it did not answer within {} s", limit.as_secs())),
    }
}

fn forward(stdout: impl Read, tx: &mpsc::Sender<String>) {
    let lines = BufReader::new(stdout).lines().map_while(Result::ok);
    for line in lines {
        if tx.send(line).is_err() {
            return;
        }
    }
}

fn gather(rx: &mpsc::Receiver<String>, deadline: Instant, done: fn(&[String]) -> bool) -> Vec<String> {
    let mut lines = Vec::new();
    while !done(&lines) {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            break;
        }
        match rx.recv_timeout(left) {
            Ok(line) => lines.push(line),
            Err(_) => break,
        }
    }
    lines
}

#[cfg(test)]
mod tests;
