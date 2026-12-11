//! A live process a test did not start, named by its PID so that the number is
//! also a port. A test can't use a process of its own for that: PIDs climb until
//! the counter wraps (at 99999 on macOS, at `pid_max` on Linux, and Windows has
//! no such bound), so a process started now can have a PID above 65535, which is
//! no port. Processes started long before have lower PIDs on every system proc
//! runs on. A test only reads about such a process, previews a command on it
//! (`--dry-run`) or is asked about it and answers no: nothing acts on it.

// not every test file that includes it calls every function
#![allow(dead_code)]

use serde_json::Value;
use std::collections::HashMap;
use std::process::Command;

/// How many candidates a test tries before it falls back to its partial check.
/// A candidate is passed over when its port is taken (36 of the 65,535 ports
/// had a listener on the Mac this was written on, on 2026-12-10: about one in
/// 1,800) or when it ends during the test. The candidates come oldest first,
/// running for hours or days on a desktop; in a build sandbox (the Nix job)
/// every process is young, and five that all end mid-test say the machine has
/// no lasting stand-in, which the partial check is for
pub const TRIES: usize = 5;

/// A process that may stand for the number
#[derive(Debug)]
pub struct Candidate {
    pub pid: u32,
    /// Its owner's user ID, where `ps` gives it (Unix)
    pub uid: Option<u32>,
}

/// `proc <args> --json`: its exit code and the document it printed
fn proc_json(args: &[&str]) -> (Option<i32>, Value) {
    let out = Command::new(env!("CARGO_BIN_EXE_proc"))
        .args(args)
        .arg("--json")
        .env("NO_COLOR", "1")
        .output()
        .expect("run proc");
    let json = serde_json::from_slice(&out.stdout).unwrap_or(Value::Null);
    (out.status.code(), json)
}

/// The live processes whose PID is from 1024 to 65535 (ports below 1024 only
/// root may bind on Linux and the BSDs), other than the test itself, the
/// processes it started (other tests' listeners, which end with their test)
/// and the processes proc runs under, oldest first
pub fn candidates() -> Vec<Candidate> {
    let (_, list) = proc_json(&["list"]);
    let owners = owners_and_ages();
    let own = std::process::id();
    let processes = list["processes"].as_array().cloned().unwrap_or_default();
    let parents: HashMap<u64, u64> = processes
        .iter()
        .filter_map(|p| Some((p["pid"].as_u64()?, p["parent_pid"].as_u64()?)))
        .collect();
    // up the parents to the test; a chain longer than any process tree is a loop
    let started_by_test = |p: &Value| {
        std::iter::successors(p["parent_pid"].as_u64(), |pid| parents.get(pid).copied())
            .take(64)
            .any(|pid| pid == u64::from(own))
    };
    let mut found: Vec<(Option<u64>, Candidate)> = processes
        .iter()
        .filter(|p| p["runs_proc"] != Value::Bool(true) && !started_by_test(p))
        .filter_map(|p| {
            let pid = u32::try_from(p["pid"].as_u64()?).ok()?;
            let (uid, age) = owners
                .iter()
                .find(|(listed, _, _)| *listed == pid)
                .map_or((None, None), |(_, uid, age)| (Some(*uid), Some(*age)));
            let age = age.or_else(|| p["uptime_secs"].as_u64());
            Some((age, Candidate { pid, uid }))
        })
        .filter(|(_, c)| (1024..=65_535).contains(&c.pid) && c.pid != own)
        .collect();
    // the oldest first; a process with no known age after every one with one
    found.sort_by_key(|(age, c)| (std::cmp::Reverse(*age), c.pid));
    found.into_iter().map(|(_, c)| c).collect()
}

/// Each process's PID, owner and age in seconds, from `ps` (none on Windows)
fn owners_and_ages() -> Vec<(u32, u32, u64)> {
    let Ok(out) = Command::new("ps")
        .args(["-A", "-o", "pid=,uid=,etime="])
        .output()
    else {
        return Vec::new();
    };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            let pid = words.next()?.parse().ok()?;
            let uid = words.next()?.parse().ok()?;
            Some((pid, uid, elapsed(words.next()?)?))
        })
        .collect()
}

/// `ps`'s elapsed time, `[[dd-]hh:]mm:ss`, in seconds
fn elapsed(etime: &str) -> Option<u64> {
    let (days, clock) = etime.split_once('-').unwrap_or(("0", etime));
    let mut seconds = 0;
    for part in clock.split(':') {
        seconds = seconds * 60 + part.parse::<u64>().ok()?;
    }
    Some(days.parse::<u64>().ok()? * 86_400 + seconds)
}

/// The name proc reads for `pid`, or `None` once it has ended
pub fn name_of(pid: u32) -> Option<String> {
    let (_, info) = proc_json(&["info", &pid.to_string()]);
    (info["found_count"] == 1)
        .then(|| info["processes"][0]["name"].as_str().map(str::to_string))
        .flatten()
}

/// Whether `pid` has ended: `proc info` finds no such process (exit 2,
/// `not_found`). A test whose step failed asks this before it blames proc: a
/// borrowed process may end at any time, and the test then passes it over
pub fn gone(pid: u32) -> bool {
    let (code, info) = proc_json(&["info", &pid.to_string()]);
    code == Some(2) && info["reason"] == "not_found"
}

/// Whether nothing listens on `port`, as proc sees it (`on` exits 2)
pub fn port_is_free(port: u32) -> bool {
    proc_json(&["on", &format!(":{port}")]).0 == Some(2)
}
