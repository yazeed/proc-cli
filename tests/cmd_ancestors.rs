//! Neither a name target nor a sweep (`stuck --kill`, `orphans --kill`,
//! `unstick` without a target) acts on the shell that ran proc.
//!
//! `sh -c "proc by <name>"` has the name in its own command line, and a shell
//! started under that name has it as its name too, so a lookup that did not
//! skip proc's ancestors would list the shell, and `kill` would take it
//! down. Unix only: the test needs a shell it can start under a name of its
//! own.
#![cfg(unix)]

mod built;
mod skip;

use assert_cmd::cargo::CommandCargoExt;
use std::os::unix::process::CommandExt;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

/// A name no other process has, for this call alone (the tests run at the same
/// time). Ends in `x`, so no name is the start of another.
fn unique_name() -> String {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    format!("pca{}n{n}x", std::process::id())
}

/// What proc did, run from inside a named shell
struct Inside {
    /// The shell's PID: an ancestor of the proc it ran
    shell: u32,
    /// What proc printed on stdout, after the shell's PID line
    out: String,
    /// What proc printed on stderr
    err: String,
    code: i32,
}

/// Run `proc <args>` from inside a shell that is called `name` (its first
/// argument, so it matches the name exactly) and has `name` in its command
/// line, working in `dir`. The shell prints its PID first, which is split off.
fn from_inside_a_shell(name: &str, dir: &std::path::Path, args: &[&str]) -> Inside {
    let proc_path = Command::cargo_bin("proc").unwrap();
    let script = format!(
        "echo $$; '{}' {}; code=$?; exit $code",
        proc_path.get_program().to_string_lossy(),
        args.join(" ")
    );
    let output = Command::new("sh")
        .arg0(name)
        .arg("-c")
        .arg(script)
        .current_dir(dir)
        .env("NO_COLOR", "1")
        .output()
        .unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();
    let (shell, out) = stdout.split_once('\n').expect("the shell's PID line");
    Inside {
        shell: shell.trim().parse().expect("a PID"),
        out: out.to_string(),
        err: String::from_utf8(output.stderr).unwrap(),
        code: output.status.code().unwrap(),
    }
}

/// `target/debug/examples/listener`
fn listener_path() -> std::path::PathBuf {
    built::example("listener")
}

/// A copy of the listener example running as `name` in `dir`: a process that
/// has the shell's name but doesn't run proc. Killed and reaped on drop
struct Namesake(std::process::Child);

impl Namesake {
    fn start(name: &str, dir: &std::path::Path) -> Self {
        use std::io::BufRead;
        let copy = dir.join(name);
        std::fs::copy(listener_path(), &copy).unwrap();
        // a file just written can be "busy" (ETXTBSY) for an instant: a fork
        // in a parallel test still holds the write handle until it execs.
        // That clears in milliseconds, so try again, as cmd_ports does
        let mut attempts = 0;
        let mut child = loop {
            let spawned = Command::new(&copy)
                .stdout(std::process::Stdio::piped())
                .stdin(std::process::Stdio::null())
                .spawn();
            match spawned {
                Ok(child) => break child,
                Err(e) if attempts < 100 && e.kind() == std::io::ErrorKind::ExecutableFileBusy => {
                    attempts += 1;
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
                Err(e) => panic!("spawn the listener copy: {e}"),
            }
        };
        let mut line = String::new();
        std::io::BufReader::new(child.stdout.take().unwrap())
            .read_line(&mut line)
            .unwrap();
        assert!(line.starts_with("PORT "), "{line:?}");
        Namesake(child)
    }
}

impl Drop for Namesake {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn json(text: &str) -> serde_json::Value {
    serde_json::from_str(text).unwrap_or_else(|e| panic!("not one JSON document ({e}): {text}"))
}

#[test]
fn a_command_that_acts_leaves_the_shell_out_and_names_it() {
    let dir = tempfile::tempdir().unwrap();
    let name = unique_name();
    for args in [
        vec!["kill", &name, "--dry-run", "--json"],
        vec!["stop", &name, "--dry-run", "--json"],
        vec!["freeze", &name, "--dry-run", "--json"],
        vec!["thaw", &name, "--dry-run", "--json"],
        vec!["unstick", &name, "--dry-run", "--json"],
        vec!["kill", &name, "--cmd", "--dry-run", "--json"],
    ] {
        let ran = from_inside_a_shell(&name, dir.path(), &args);
        let doc = json(&ran.out);
        assert_eq!(ran.code, 2, "{args:?}: {doc}");
        assert_eq!(doc["reason"], "ruled_out", "{args:?}: {doc}");
        // the processes it left out are data too, as `ruled_out_by` is
        assert_eq!(doc["left_out"][0]["pid"], ran.shell, "{args:?}: {doc}");
        // the shell is named as the OS names it (`bash` for macOS's sh, `sh`
        // or `dash` elsewhere), whatever argv[0] it was started under
        let error = doc["error"].as_str().unwrap();
        assert!(
            error.ends_with(&format!(
                " (PID {}) matches '{name}', but proc runs under it, so it's left out",
                ran.shell
            )),
            "{args:?}: {error}"
        );
    }
    // human: the same message, and no process listed
    let ran = from_inside_a_shell(&name, dir.path(), &["kill", &name, "--dry-run"]);
    assert_eq!(ran.code, 2, "{}{}", ran.out, ran.err);
    assert!(
        ran.err
            .contains(&format!(" (PID {}) matches '{name}'", ran.shell)),
        "{}{}",
        ran.out,
        ran.err
    );
}

#[test]
fn wait_never_waits_on_the_shell_proc_runs_in() {
    let dir = tempfile::tempdir().unwrap();
    let name = unique_name();
    let started = std::time::Instant::now();
    let ran = from_inside_a_shell(
        &name,
        dir.path(),
        &["wait", &name, "--timeout", "5", "--json"],
    );
    // `--timeout 5` bounds a broken wait; a right one returns at once
    assert!(
        started.elapsed() < std::time::Duration::from_secs(4),
        "{}",
        ran.out
    );
    let doc = json(&ran.out);
    assert_eq!(ran.code, 2, "{doc}");
    assert_eq!(doc["reason"], "ruled_out", "{doc}");
}

#[test]
fn beside_another_match_the_shell_is_left_out_and_named() {
    let dir = tempfile::tempdir().unwrap();
    let name = unique_name();
    let namesake = Namesake::start(&name, dir.path());
    let ran = from_inside_a_shell(&name, dir.path(), &["kill", &name, "--dry-run", "--json"]);
    let doc = json(&ran.out);
    assert_eq!(ran.code, 0, "{doc}");
    let pids: Vec<u64> = doc["processes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["pid"].as_u64().unwrap())
        .collect();
    assert_eq!(pids, vec![u64::from(namesake.0.id())], "{doc}");
    let left_out = doc["left_out"]
        .as_array()
        .unwrap_or_else(|| panic!("{doc}"));
    assert_eq!(left_out.len(), 1, "{doc}");
    assert_eq!(left_out[0]["pid"], ran.shell, "{doc}");
    let shell_name = left_out[0]["name"].as_str().unwrap();
    let ran = from_inside_a_shell(&name, dir.path(), &["kill", &name, "--dry-run"]);
    assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
    assert!(
        ran.out.contains(&format!(
            "⚠ Left out: {shell_name} (PID {}), which runs this proc",
            ran.shell
        )),
        "{}",
        ran.out
    );
}

/// The object in `doc`, at any depth, that describes process `pid`
fn object_for(doc: &serde_json::Value, pid: u32) -> Option<&serde_json::Value> {
    match doc {
        serde_json::Value::Object(map) => {
            if map.get("pid").and_then(serde_json::Value::as_u64) == Some(u64::from(pid))
                && map.contains_key("name")
            {
                return Some(doc);
            }
            map.values().find_map(|value| object_for(value, pid))
        }
        serde_json::Value::Array(items) => items.iter().find_map(|value| object_for(value, pid)),
        _ => None,
    }
}

#[test]
fn a_command_that_reads_lists_the_shell_and_marks_it() {
    let dir = tempfile::tempdir().unwrap();
    let name = unique_name();
    for args in [
        vec!["by", &name, "--json"],
        vec!["list", &name, "--json"],
        vec!["in", ".", "--by", &name, "--json"],
        vec!["info", &name, "--json"],
        vec!["why", &name, "--json"],
        vec!["on", &name, "--json"],
        vec!["tree", &name, "--json"],
    ] {
        let ran = from_inside_a_shell(&name, dir.path(), &args);
        let doc = json(&ran.out);
        assert_eq!(ran.code, 0, "{args:?}: {doc}");
        let shell = object_for(&doc, ran.shell).unwrap_or_else(|| panic!("{args:?}: {doc}"));
        assert_eq!(shell["runs_proc"], true, "{args:?}: {doc}");
        assert!(doc.get("left_out").is_none(), "{args:?}: {doc}");
    }
    // human: the list, then the note
    let ran = from_inside_a_shell(&name, dir.path(), &["by", &name]);
    assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
    let last = ran.out.trim_end().lines().last().unwrap();
    assert!(
        last.starts_with("ℹ Includes ")
            && last.ends_with(&format!(" (PID {}), which runs this proc", ran.shell)),
        "{}",
        ran.out
    );
}

#[test]
fn a_command_line_search_leaves_the_shell_out_and_names_it() {
    let dir = tempfile::tempdir().unwrap();
    let name = unique_name();
    for args in [
        vec!["by", &name, "--cmd", "--json"],
        vec!["in", ".", "--by", &name, "--cmd", "--json"],
        vec!["info", &name, "--cmd", "--json"],
        vec!["why", &name, "--cmd", "--json"],
        vec!["on", &name, "--cmd", "--json"],
        vec!["tree", &name, "--cmd", "--json"],
    ] {
        let ran = from_inside_a_shell(&name, dir.path(), &args);
        let doc = json(&ran.out);
        assert_eq!(ran.code, 2, "{args:?}: {doc}");
        assert_eq!(doc["reason"], "ruled_out", "{args:?}: {doc}");
        // the shell is in `left_out` (where a document has it), and in no result
        let mut results = doc.clone();
        if let Some(map) = results.as_object_mut() {
            map.remove("left_out");
        }
        assert!(object_for(&results, ran.shell).is_none(), "{args:?}: {doc}");
    }
    // `list` lists what it finds, and says what it left out
    let ran = from_inside_a_shell(&name, dir.path(), &["list", &name, "--cmd", "--json"]);
    let doc = json(&ran.out);
    assert_eq!(ran.code, 0, "{doc}");
    assert_eq!(doc["left_out"][0]["pid"], ran.shell, "{doc}");
    let ran = from_inside_a_shell(&name, dir.path(), &["list", &name, "--cmd"]);
    assert!(
        ran.out
            .contains(&format!(" (PID {}), which runs this proc", ran.shell))
            && ran.out.contains("⚠ Left out: "),
        "{}",
        ran.out
    );
}

#[test]
fn every_listing_marks_the_processes_proc_runs_under() {
    let dir = tempfile::tempdir().unwrap();
    let name = unique_name();
    // a full list: the shell is there, marked, and nothing chose it by name, so
    // there is no note; a process proc doesn't run under (one the test starts:
    // in a bare jail every other process is one of proc's ancestors) has no
    // `runs_proc`
    let other = Sleeper::start();
    let ran = from_inside_a_shell(&name, dir.path(), &["list", "--json"]);
    let doc = json(&ran.out);
    let shell = object_for(&doc, ran.shell).unwrap_or_else(|| panic!("{doc}"));
    assert_eq!(shell["runs_proc"], true, "{doc}");
    let unmarked = object_for(&doc, other.0.id()).unwrap_or_else(|| panic!("{doc}"));
    assert!(unmarked.get("runs_proc").is_none(), "{doc}");
    let ran = from_inside_a_shell(&name, dir.path(), &["list"]);
    assert!(!ran.out.contains("ℹ Includes"), "{}", ran.out);

    // `for .`: the shell works in this directory. A system that shows open
    // files only to root (FreeBSD's security.bsd.unprivileged_proc_debug=0, as
    // a ports build had) lets proc see no holder, and proc says so
    let ran = from_inside_a_shell(&name, dir.path(), &["for", ".", "--json"]);
    let doc = json(&ran.out);
    if doc["reason"] == "permission_denied" {
        assert_eq!(ran.code, 3, "{doc}");
        skip::skipped("this system shows processes' open files only to root");
        return;
    }
    let shell = object_for(&doc, ran.shell).unwrap_or_else(|| panic!("{doc}"));
    assert_eq!(shell["runs_proc"], true, "{doc}");
}

#[test]
fn watch_lists_the_shell_its_name_matches_and_marks_it() {
    let dir = tempfile::tempdir().unwrap();
    let name = unique_name();
    // a snapshot (no terminal): the shell, then the note
    let ran = from_inside_a_shell(&name, dir.path(), &["watch", &name]);
    assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
    assert!(ran.out.contains(&ran.shell.to_string()), "{}", ran.out);
    let last = ran.out.trim_end().lines().last().unwrap();
    assert!(last.starts_with("ℹ Includes "), "{}", ran.out);
    // one JSON frame
    let ran = from_inside_a_shell(
        &name,
        dir.path(),
        &["watch", &name, "--json", "|", "head", "-n1"],
    );
    let frame = json(ran.out.lines().next().unwrap());
    let shell = object_for(&frame, ran.shell).unwrap_or_else(|| panic!("{frame}"));
    assert_eq!(shell["runs_proc"], true, "{frame}");
    // with --cmd it is left out, and said, in the snapshot and in every frame
    let ran = from_inside_a_shell(&name, dir.path(), &["watch", &name, "--cmd"]);
    assert!(
        ran.out.contains("⚠ Left out: ")
            && ran
                .out
                .contains(&format!(" (PID {}), which runs this proc", ran.shell)),
        "{}",
        ran.out
    );
    let ran = from_inside_a_shell(
        &name,
        dir.path(),
        &["watch", &name, "--cmd", "--json", "|", "head", "-n1"],
    );
    let frame = json(ran.out.lines().next().unwrap());
    assert_eq!(frame["left_out"][0]["pid"], ran.shell, "{frame}");
}

#[test]
fn watch_cmd_beside_another_match_leaves_the_shell_out_of_every_frame() {
    let dir = tempfile::tempdir().unwrap();
    let name = unique_name();
    let other = Namesake::start(&name, dir.path());
    let ran = from_inside_a_shell(
        &name,
        dir.path(),
        &["watch", &name, "--cmd", "--json", "|", "head", "-n1"],
    );
    let frame = json(ran.out.lines().next().unwrap());
    assert_eq!(frame["left_out"][0]["pid"], ran.shell, "{frame}");
    let listed: Vec<u64> = frame["processes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["pid"].as_u64().unwrap())
        .collect();
    assert!(listed.contains(&u64::from(other.0.id())), "{frame}");
    assert!(!listed.contains(&u64::from(ran.shell)), "{frame}");
}

#[test]
fn a_command_line_search_never_counts_procs_own_arguments() {
    let dir = tempfile::tempdir().unwrap();
    let name = unique_name();
    // the shell's command line holds the pattern only because it ran proc
    let pattern = format!("zq{name}");
    let ran = from_inside_a_shell(&name, dir.path(), &["by", &pattern, "--cmd", "--json"]);
    let doc = json(&ran.out);
    assert_eq!(ran.code, 2, "{doc}");
    assert_eq!(doc["reason"], "not_found", "{doc}");
    assert!(doc.get("left_out").is_none(), "{doc}");
    let ran = from_inside_a_shell(&name, dir.path(), &["by", &pattern, "--cmd"]);
    assert!(!ran.out.contains("Left out"), "{}", ran.out);
}

#[test]
fn several_targets_still_say_what_they_left_out() {
    let dir = tempfile::tempdir().unwrap();
    let name = unique_name();
    // A process the test starts is found. Not PID 1: in a jail, and for a
    // user who may not see root's processes (security.bsd.see_other_uids=0),
    // there is none, which a FreeBSD ports build showed
    let other = Sleeper::start();
    let pid = other.pid();
    // the name matched only the shell, left out with --cmd
    for args in [
        vec!["why", &name, &pid, "--cmd", "--json"],
        vec!["on", &name, &pid, "--cmd", "--json"],
        vec!["info", &name, &pid, "--cmd", "--json"],
    ] {
        let ran = from_inside_a_shell(&name, dir.path(), &args);
        let doc = json(&ran.out);
        assert_eq!(ran.code, 0, "{args:?}: {doc}");
        assert_eq!(doc["left_out"][0]["pid"], ran.shell, "{args:?}: {doc}");
    }
    // `<name> <nothing>`: the left-out line quotes only the name that matched
    // the shell, the target that matched nothing is said too, and the JSON
    // lists both targets
    let ghost = format!("{name}ghost");
    for args in [
        vec!["why", &name, &ghost, "--cmd", "--json"],
        vec!["on", &name, &ghost, "--cmd", "--json"],
        vec!["kill", &name, &ghost, "--dry-run", "--json"],
        vec!["stop", &name, &ghost, "--dry-run", "--json"],
        vec!["info", &name, &ghost, "--cmd", "--json"],
    ] {
        let ran = from_inside_a_shell(&name, dir.path(), &args);
        let doc = json(&ran.out);
        assert_eq!(ran.code, 2, "{args:?}: {doc}");
        assert_eq!(doc["reason"], "ruled_out", "{args:?}: {doc}");
        assert_eq!(doc["left_out"][0]["pid"], ran.shell, "{args:?}: {doc}");
        assert_eq!(
            doc["not_found"],
            serde_json::json!([&name, &ghost]),
            "{args:?}: {doc}"
        );
        let error = doc["error"].as_str().unwrap();
        assert!(error.contains(&ghost.to_string()), "{args:?}: {error}");
        if args[0] != "info" {
            assert!(
                error.contains(&format!("matches '{name}',")),
                "{args:?}: {error}"
            );
            assert!(
                error.contains(&format!("No process found matching '{ghost}'")),
                "{args:?}: {error}"
            );
        }
    }
}

/// A `sleep` the test starts: a process every user and every jail can see.
/// Killed and reaped on drop
struct Sleeper(std::process::Child);

impl Sleeper {
    fn start() -> Self {
        Sleeper(Command::new("sleep").arg("60").spawn().unwrap())
    }

    fn pid(&self) -> String {
        self.0.id().to_string()
    }
}

impl Drop for Sleeper {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn people_are_told_what_was_kept_and_what_was_left_out() {
    let dir = tempfile::tempdir().unwrap();
    let name = unique_name();
    // a process with the shell's name that doesn't run proc: every command
    // below finds it, so each prints its whole answer around the line
    let _namesake = Namesake::start(&name, dir.path());
    let kept = |out: &str, shell: u32| {
        out.lines().any(|line| {
            line.starts_with("ℹ Includes ")
                && line.ends_with(&format!(" (PID {shell}), which runs this proc"))
        })
    };
    let left = |out: &str, shell: u32| {
        out.lines().any(|line| {
            line.starts_with("⚠ Left out: ")
                && line.ends_with(&format!(" (PID {shell}), which runs this proc"))
        })
    };
    for args in [
        vec!["by", &name],
        vec!["info", &name],
        vec!["on", &name],
        vec!["why", &name],
        vec!["tree", &name],
        vec!["tree", &name, "--ancestors"],
        vec!["list", &name],
        vec!["in", ".", "--by", &name],
    ] {
        let ran = from_inside_a_shell(&name, dir.path(), &args);
        assert_eq!(ran.code, 0, "{args:?}: {}{}", ran.out, ran.err);
        assert!(kept(&ran.out, ran.shell), "{args:?}: {}", ran.out);
    }
    for args in [
        vec!["by", &name, "--cmd"],
        vec!["info", &name, "--cmd"],
        vec!["on", &name, "--cmd"],
        vec!["why", &name, "--cmd"],
        vec!["tree", &name, "--cmd"],
        vec!["tree", &name, "--ancestors", "--cmd"],
        vec!["in", ".", "--by", &name, "--cmd"],
    ] {
        let ran = from_inside_a_shell(&name, dir.path(), &args);
        assert_eq!(ran.code, 0, "{args:?}: {}{}", ran.out, ran.err);
        assert!(left(&ran.out, ran.shell), "{args:?}: {}", ran.out);
    }
    // in JSON, beside the process it found
    let ran = from_inside_a_shell(&name, dir.path(), &["info", &name, "--cmd", "--json"]);
    let doc = json(&ran.out);
    assert_eq!(doc["left_out"][0]["pid"], ran.shell, "{doc}");
    assert_eq!(doc["count"], 1, "{doc}");
}

/// What happened when proc ran from a shell that a sweep could find
struct Swept {
    /// The shell's PID: proc's parent
    shell: u32,
    /// proc's JSON document
    doc: serde_json::Value,
    /// Whether the shell lived on to write its `done` file after proc exited
    survived: bool,
}

impl Swept {
    /// The shell is in `left_out`, by PID
    fn left_out(&self) -> bool {
        self.doc["left_out"]
            .as_array()
            .is_some_and(|left| left.iter().any(|a| a["pid"] == self.shell))
    }

    /// The shell is among the processes the command listed or acted on
    fn listed(&self) -> bool {
        self.doc["processes"]
            .as_array()
            .is_some_and(|list| list.iter().any(|p| p["pid"] == self.shell))
    }
}

/// Wait up to 15 seconds for `file` in `dir`
fn appears(dir: &std::path::Path, file: &str) -> bool {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
    while std::time::Instant::now() < deadline {
        if dir.join(file).exists() {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    false
}

/// Run `proc <args> --json` in `dir` from a shell that stays busy until proc
/// exits, so `stuck` and `unstick` can find it, and then writes `done`. A
/// sweep that acted on proc's own parent would end the shell first. The loop
/// also ends once proc has written its document: the FreeBSD and NetBSD `sh`
/// don't reap a finished background job while busy in a loop, so `kill -0`
/// keeps finding it, a zombie; `wait` then reaps it. A proc still running
/// after a minute (a run takes a few seconds) fails the test with what it and
/// the shell were doing, instead of holding it forever
fn from_a_busy_shell(dir: &std::path::Path, args: &[&str]) -> Swept {
    let proc_path = Command::cargo_bin("proc").unwrap();
    let script = format!(
        "echo $$ > shell.pid; '{}' {} --json > out.json 2>err.txt & p=$!; \
         echo $p > proc.pid; while kill -0 $p 2>/dev/null && [ ! -s out.json ]; do :; done; \
         wait $p; echo ok > done",
        proc_path.get_program().to_string_lossy(),
        args.join(" ")
    );
    let mut shell = Command::new("sh")
        .args(["-c", &script])
        .current_dir(dir)
        .stdin(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while shell.try_wait().unwrap().is_none() {
        if std::time::Instant::now() > deadline {
            let report = hung_report(dir, shell.id());
            if let Some(pid) = read_pid(dir, "proc.pid") {
                let _ = Command::new("kill").args(["-9", &pid.to_string()]).status();
            }
            let _ = shell.kill();
            let _ = shell.wait();
            panic!("{args:?}: proc was still running after 60 seconds\n{report}");
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    swept(dir)
}

fn read_pid(dir: &std::path::Path, file: &str) -> Option<u32> {
    std::fs::read_to_string(dir.join(file))
        .ok()?
        .trim()
        .parse()
        .ok()
}

/// What a proc that did not end, and the busy shell it runs under, were doing:
/// their `ps` rows (with the kernel wait channel), the kernel stack of proc
/// where the system gives one (FreeBSD's `procstat -kk`), and proc's stderr
fn hung_report(dir: &std::path::Path, shell: u32) -> String {
    let run = |program: &str, args: &[&str]| {
        Command::new(program)
            .args(args)
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_else(|e| format!("{program}: {e}\n"))
    };
    let proc_pid = read_pid(dir, "proc.pid");
    let ours: Vec<String> = [Some(shell), proc_pid]
        .into_iter()
        .flatten()
        .map(|p| p.to_string())
        .collect();
    let ps = run("ps", &["-ax", "-o", "pid,ppid,stat,wchan,time,command"]);
    let rows: Vec<&str> = ps
        .lines()
        .enumerate()
        .filter(|(i, line)| {
            *i == 0
                || line
                    .split_whitespace()
                    .take(2)
                    .any(|col| ours.iter().any(|p| p == col))
        })
        .map(|(_, line)| line)
        .collect();
    let stack = proc_pid
        .map(|p| run("procstat", &["-kk", &p.to_string()]))
        .unwrap_or_default();
    let stderr = std::fs::read_to_string(dir.join("err.txt")).unwrap_or_default();
    format!(
        "shell {shell}, proc {proc_pid:?}\n{}\n{stack}\nproc's stderr:\n{stderr}",
        rows.join("\n")
    )
}

/// Run `proc <args> --json` in `dir` from a shell whose parent has exited,
/// so the shell is an orphan, and which writes `done` after proc exits
fn from_an_orphan_shell(dir: &std::path::Path, args: &[&str]) -> Swept {
    let proc_path = Command::cargo_bin("proc").unwrap();
    let inner = format!(
        "while [ \"$(ps -o ppid= -p $$ | tr -d ' ')\" != 1 ]; do sleep 0.05; done\n\
         echo $$ > shell.pid\n\
         '{}' {} --json > out.json 2>/dev/null\n\
         echo ok > done\n",
        proc_path.get_program().to_string_lossy(),
        args.join(" ")
    );
    std::fs::write(dir.join("inner.sh"), inner).unwrap();
    let _ = Command::new("sh")
        .args(["-c", "sh ./inner.sh >/dev/null 2>&1 </dev/null &"])
        .current_dir(dir)
        .stdin(std::process::Stdio::null())
        .status()
        .unwrap();
    // shell.pid comes once the shell is an orphan, just before proc runs;
    // done comes after proc exits, unless proc ended the shell first
    assert!(
        appears(dir, "shell.pid"),
        "the shell never became an orphan"
    );
    appears(dir, "done");
    swept(dir)
}

/// What the run left in `dir`. When proc ended its own shell, proc may still
/// be writing, so the document is parsed only when the shell lived on; the
/// tests check `survived` first
fn swept(dir: &std::path::Path) -> Swept {
    let pid = std::fs::read_to_string(dir.join("shell.pid")).unwrap();
    let survived = dir.join("done").exists();
    let out = std::fs::read_to_string(dir.join("out.json")).unwrap_or_default();
    Swept {
        shell: pid.trim().parse().expect("a PID"),
        doc: if survived {
            json(&out)
        } else {
            serde_json::Value::String(out)
        },
        survived,
    }
}

#[test]
fn orphans_kill_never_kills_the_shell_proc_runs_in() {
    let dir = tempfile::tempdir().unwrap();
    let ran = from_an_orphan_shell(dir.path(), &["orphans", "--in", ".", "--kill", "--yes"]);
    assert!(ran.survived, "{}", ran.doc);
    assert!(!ran.listed(), "{}", ran.doc);
    assert!(ran.left_out(), "{}", ran.doc);
    assert_eq!(ran.doc["success"], true, "{}", ran.doc);
}

#[test]
fn orphans_alone_still_lists_the_shell_and_marks_it() {
    let dir = tempfile::tempdir().unwrap();
    let ran = from_an_orphan_shell(dir.path(), &["orphans", "--in", "."]);
    let shell = ran.doc["processes"]
        .as_array()
        .and_then(|list| list.iter().find(|p| p["pid"] == ran.shell))
        .unwrap_or_else(|| panic!("the orphan shell is listed: {}", ran.doc));
    assert_eq!(shell["runs_proc"], true, "{}", ran.doc);
    assert!(ran.doc.get("left_out").is_none(), "{}", ran.doc);
}

/// Each sweep that finds stuck processes by itself leaves out the busy shell
/// proc runs in. Whether the shell looks stuck depends on it getting over half
/// a core, so a few tries; whatever the load, it is never acted on
#[test]
fn a_stuck_sweep_never_acts_on_the_shell_proc_runs_in() {
    for args in [
        &["stuck", "--timeout", "0", "--in", ".", "--kill", "--yes"][..],
        &["unstick", "--timeout", "0", "--in", ".", "--yes"][..],
        &["unstick", "--timeout", "0", "--in", ".", "--force", "--yes"][..],
    ] {
        let mut seen = false;
        for _ in 0..5 {
            let dir = tempfile::tempdir().unwrap();
            let ran = from_a_busy_shell(dir.path(), args);
            assert!(ran.survived, "{args:?}: {}", ran.doc);
            assert!(!ran.listed(), "{args:?}: {}", ran.doc);
            if ran.left_out() {
                seen = true;
                break;
            }
        }
        assert!(seen, "{args:?}: the busy shell was never seen as stuck");
    }
}
