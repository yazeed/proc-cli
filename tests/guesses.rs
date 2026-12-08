//! The table of guesses, as data: one row per guess of the design, run with
//! and without `--json`.
//!
//! A guess is a command line borrowed from another tool (`lsof -i :3000`,
//! `kill-port 3000`, `pgrep node`, `htop`). It changes what proc *says*, never
//! what it does (src/core/guesses.rs). Every row here runs human and `--json`
//! and checks the exit code, the `reason`, the text the tip must hold, the
//! wrong tips that must be gone, the command's own `Usage:` line, the JSON
//! contract, and that a tip never becomes a JSON key (R5).
//!
//! Placeholders in a row's `args` and `says`, filled in for every run:
//! - `{pid}`, `{port}`, `{name}`, `{dir}`: a process the test owns (the
//!   listener example), the port it listens on, its name, and a fresh
//!   directory, as in `flags.rs`
//! - `{gone}`: a number up to 65535 that no process has as its PID and nothing
//!   listens on, picked at run time by asking proc itself. A row about
//!   "nothing listens" or "no such PID" never writes 3000 or 4000: those are
//!   real dev ports and PIDs on a developer's machine
//!
//! Every row that names a command that changes processes carries `--dry-run`.
//! A tip row fails while parsing, so no process is looked up or touched.

mod built;
mod contract;

use assert_cmd::Command;
use clap::CommandFactory;
use proc_cli::cli::Cli;
use proc_cli::core::guesses::{plain_usage, shape_of, Typed, GUESSES};
use serde_json::Value;
use std::io::{BufRead, BufReader};
use std::process::{Child, Stdio};

/// One guess: `proc <args...>`, and what it must answer
struct Row {
    /// The row's number in the design's section 9
    n: u16,
    args: &'static [&'static str],
    exit: i32,
    /// The exit code on Windows, where it differs
    windows_exit: Option<i32>,
    /// The `reason` of the error: `invalid_input` for a parse error
    reason: Option<&'static str>,
    /// Fragments that must be in stderr (human) and in the JSON `error`
    says: &'static [&'static str],
    /// Wrong tips that must be gone: `'--sort'`, `'wait'`, `'--in'`, `'--cmd'`
    never: &'static [&'static str],
    /// Rows that work: fragments of the `note:` line on stderr, which is absent
    /// under `--json`
    note: &'static [&'static str],
}

/// A parse error: exit 4, `invalid_input`, nothing said yet
const BASE: Row = Row {
    n: 0,
    args: &[],
    exit: 4,
    windows_exit: None,
    reason: Some("invalid_input"),
    says: &[],
    never: &[],
    note: &[],
};

const ROWS: &[Row] = &[
    // A. Free a port, kill what is on a port
    Row {
        n: 20,
        args: &["fuser", "-k", "3000/tcp"],
        says: &["what holds port 3000, killed and checked free: proc free :3000"],
        never: &["'unstick'", "'for'"],
        ..BASE
    },
    Row {
        n: 20,
        args: &["fuser", "-k", "{port}/tcp"],
        says: &["what holds port {port}, killed and checked free: proc free :{port}"],
        never: &["'unstick'", "'for'"],
        ..BASE
    },
    Row {
        n: 21,
        args: &["fuser", "3000/tcp"],
        says: &["what holds port 3000: proc on :3000"],
        never: &["'unstick'", "'for'"],
        ..BASE
    },
    Row {
        n: 22,
        args: &["kill-port", "3000"],
        says: &["what holds port 3000, killed and checked free: proc free :3000"],
        never: &["'kill'", "'info'", "'list'"],
        ..BASE
    },
    Row {
        n: 22,
        args: &["kill-port", "{gone}"],
        says: &["what holds port {gone}, killed and checked free: proc free :{gone}"],
        never: &["'kill'", "'info'", "'list'"],
        ..BASE
    },
    Row {
        n: 23,
        args: &["kill-port", "--port", "3000"],
        says: &["what holds port 3000, killed and checked free: proc free :3000"],
        never: &["'kill'", "'info'", "'list'"],
        ..BASE
    },
    Row {
        n: 24,
        args: &["kill-port", "3000", "--method", "udp"],
        says: &["proc free :3000; proc sees TCP ports only"],
        never: &["'kill'", "'info'", "'list'"],
        ..BASE
    },
    Row {
        n: 25,
        args: &["kill-port", "3000", "4000"],
        says: &["killed and checked free: proc free :3000 :4000"],
        never: &["'kill'", "'info'", "'list'"],
        ..BASE
    },
    Row {
        n: 26,
        args: &["portview", "kill", "3000", "--force"],
        says: &["what holds port 3000, killed and checked free: proc free :3000"],
        never: &["'kill'", "'info'", "'list'"],
        ..BASE
    },
    Row {
        n: 27,
        args: &["killall", "node", "--dry-run"],
        says: &["every process named node, sent TERM like killall: proc stop node (proc kill node sends KILL)"],
        never: &["'kill'"],
        ..BASE
    },
    Row {
        n: 28,
        args: &["pkill", "node", "--dry-run"],
        says: &["every process named node, sent TERM like pkill: proc stop node (proc kill node sends KILL)"],
        never: &["'kill'"],
        ..BASE
    },
    Row {
        n: 29,
        args: &["pkill", "-f", "node", "--dry-run"],
        says: &["node anywhere in the command line, like pkill -f: proc stop node --cmd (proc kill node --cmd sends KILL)"],
        never: &["'kill'"],
        ..BASE
    },
    // B. What is on a port, who holds it
    Row {
        n: 37,
        args: &["what", ":3000"],
        says: &["what is on port 3000: proc on :3000"],
        never: &["'wait'", "'watch'", "'why'"],
        ..BASE
    },
    Row {
        n: 38,
        args: &["who", ":3000"],
        says: &["what is on port 3000: proc on :3000"],
        never: &["'wait'", "'watch'", "'why'"],
        ..BASE
    },
    Row {
        n: 39,
        args: &["who", "3000"],
        says: &["port 3000: proc on :3000; PID 3000: proc on 3000"],
        never: &["'wait'", "'watch'", "'why'"],
        ..BASE
    },
    Row {
        n: 40,
        args: &["whois", ":3000"],
        says: &["what is on port 3000: proc on :3000"],
        never: &["'wait'", "'watch'", "'why'"],
        ..BASE
    },
    Row {
        n: 41,
        args: &["find", "node"],
        says: &["processes named node: proc by node"],
        never: &["'in'", "'info'", "'for'"],
        ..BASE
    },
    Row {
        n: 42,
        args: &["find", ":3000"],
        says: &["what is on port 3000: proc on :3000"],
        never: &["'in'", "'info'", "'for'"],
        ..BASE
    },
    // a path or a phrase is no name: no tip beats a wrong tip
    Row {
        n: 41, // `find` with a path
        args: &["find", ".", "-name", "foo"],
        never: &["proc by", "tip:", "Try:"],
        ..BASE
    },
    Row {
        n: 41, // `find` with a path
        args: &["find", "/var/log"],
        never: &["proc by", "tip:", "Try:"],
        ..BASE
    },
    Row {
        n: 38, // `who` with a phrase
        args: &["who", "am", "i"],
        never: &["proc by", "tip:", "Try:"],
        ..BASE
    },
    // a bare claimed verb has nothing to read: no tip of any kind, not the
    // distance tip (`who` is not `why`, `pkill` is not `kill`). The typos the
    // spec keeps still get theirs. `n` is the row the bare form belongs to
    Row {
        n: 38, // bare `who`
        args: &["who"],
        never: &["tip:", "Try:", "did you mean"],
        ..BASE
    },
    Row {
        n: 28, // bare `pkill`
        args: &["pkill"],
        never: &["tip:", "Try:", "did you mean"],
        ..BASE
    },
    Row {
        n: 22, // bare `kill-port`
        args: &["kill-port"],
        never: &["tip:", "Try:", "did you mean"],
        ..BASE
    },
    Row {
        n: 44, // bare `grep`
        args: &["grep"],
        never: &["tip:", "Try:", "did you mean"],
        ..BASE
    },
    Row {
        n: 54, // bare `port`: a kept typo of ports
        args: &["port"],
        says: &["did you mean 'ports'?"],
        ..BASE
    },
    Row {
        n: 164, // bare `pstree`: its row says tree
        args: &["pstree"],
        says: &["the process tree: proc tree"],
        ..BASE
    },
    // UDP spellings: proc sees TCP ports only, and says so
    Row {
        n: 21,
        args: &["fuser", "53/udp"],
        says: &["what holds port 53: proc on :53; proc sees TCP ports only"],
        ..BASE
    },
    Row {
        n: 47,
        args: &["lsof", "-i", "udp:53"],
        says: &["what is on port 53: proc on :53; proc sees TCP ports only"],
        ..BASE
    },
    Row {
        n: 24,
        args: &["kill-port", "3000", "--method=udp"],
        says: &["proc free :3000; proc sees TCP ports only"],
        ..BASE
    },
    Row {
        n: 43,
        args: &["search", "node"],
        says: &["processes named node: proc by node"],
        never: &["'stop'", "'watch'"],
        ..BASE
    },
    Row {
        n: 44,
        args: &["grep", "node"],
        says: &["node anywhere in the name or command line, like ps | grep node: proc by node --cmd"],
        never: &["'stop'"],
        ..BASE
    },
    Row {
        n: 45,
        args: &["show", "1"],
        says: &["everything about PID 1: proc info 1"],
        never: &["'stop'"],
        ..BASE
    },
    Row {
        n: 46,
        args: &["show", ":5000"],
        says: &["everything about what holds port 5000: proc info :5000"],
        never: &["'stop'"],
        ..BASE
    },
    Row {
        n: 47,
        args: &["lsof", "-i", ":3000"],
        says: &["what is on port 3000: proc on :3000"],
        never: &["'stop'", "'list'"],
        ..BASE
    },
    Row {
        n: 48,
        args: &["lsof", "-i:3000"],
        says: &["what is on port 3000: proc on :3000"],
        never: &["'stop'", "'list'"],
        ..BASE
    },
    Row {
        n: 49,
        args: &["lsof", "-t", "-i", ":3000"],
        says: &["what is on port 3000: proc on :3000 (the PIDs are in its --json)"],
        never: &["'stop'", "'list'"],
        ..BASE
    },
    Row {
        n: 50,
        args: &["lsof", "-p", "1"],
        says: &["PID 1 with its open files and ports: proc info 1"],
        never: &["'stop'", "'list'"],
        ..BASE
    },
    Row {
        n: 51,
        args: &["netstat", "-tlnp"],
        says: &["the listening TCP ports with their process: proc ports"],
        never: &["'tree'"],
        ..BASE
    },
    Row {
        n: 52,
        args: &["netstat", "-an"],
        says: &["the listening TCP ports with their process: proc ports"],
        never: &["'tree'"],
        ..BASE
    },
    Row {
        n: 53,
        args: &["ss", "-tlnp"],
        says: &["the listening TCP ports with their process: proc ports"],
        never: &["'stop'"],
        ..BASE
    },
    Row {
        n: 54,
        args: &["port", "3000"],
        says: &["port 3000: proc on :3000; every port: proc ports"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 55,
        args: &["port", ":3000"],
        says: &["port 3000: proc on :3000; every port: proc ports"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 56,
        args: &["ports", "3000"],
        says: &["proc ports lists every port; one port is proc on :3000"],
        ..BASE
    },
    Row {
        n: 57,
        args: &["ports", ":3000"],
        says: &["proc ports lists every port; one port is proc on :3000"],
        ..BASE
    },
    // C. Kill by name
    Row {
        n: 83,
        args: &["pgrep", "node"],
        says: &["processes named node: proc by node; part of a name or command line, like pgrep: proc by node --cmd"],
        never: &["'ports'"],
        ..BASE
    },
    Row {
        n: 84,
        args: &["pgrep", "-f", "node"],
        says: &["node anywhere in the command line, like pgrep -f: proc by node --cmd"],
        never: &["'ports'"],
        ..BASE
    },
    Row {
        n: 85,
        args: &["pgrep", "-l", "node"],
        says: &["processes named node: proc by node; part of a name or command line, like pgrep: proc by node --cmd"],
        never: &["'ports'"],
        ..BASE
    },
    Row {
        n: 87,
        args: &["pause", "node", "--dry-run"],
        says: &["pausing is freeze: proc freeze node (proc thaw node resumes)"],
        never: &["'ports'"],
        ..BASE
    },
    Row {
        n: 88,
        args: &["resume", "node", "--dry-run"],
        says: &["resuming is thaw: proc thaw node"],
        never: &["'free'", "'tree'", "'stop'"],
        ..BASE
    },
    // E. List, filter, monitor
    Row {
        n: 148,
        args: &["pid", "1234"],
        says: &["everything about PID 1234: proc info 1234"],
        never: &["'ports'"],
        ..BASE
    },
    Row {
        n: 152,
        args: &["i"],
        says: &["i is info, which needs a target: proc info node; processes in a directory are proc in ."],
        ..BASE
    },
    Row {
        n: 155,
        args: &["htop"],
        says: &["a live view: proc watch (or proc top)"],
        never: &["'watch'"],
        ..BASE
    },
    Row {
        n: 156,
        args: &["htop", "-p", "1"],
        says: &["PID 1, live: proc watch 1"],
        never: &["'watch'"],
        ..BASE
    },
    Row {
        n: 157,
        args: &["htop", "-t"],
        says: &["the process tree: proc tree"],
        never: &["'watch'"],
        ..BASE
    },
    Row {
        n: 158,
        args: &["htop", "-u", "root"],
        says: &["a live view: proc watch (or proc top)"],
        never: &["'watch'"],
        ..BASE
    },
    Row {
        n: 164,
        args: &["pstree"],
        says: &["the process tree: proc tree"],
        never: &["'list'", "'free'"],
        ..BASE
    },
    Row {
        n: 165,
        args: &["procs"],
        says: &["every process: proc list"],
        never: &["'ports'", "'orphans'"],
        ..BASE
    },
    Row {
        n: 166,
        args: &["procs", "node"],
        says: &["processes named node: proc by node (part of a name: --cmd)"],
        never: &["'ports'", "'orphans'"],
        ..BASE
    },
    Row {
        n: 167,
        args: &["portview", "3000"],
        says: &["port 3000: proc on :3000; PID 3000: proc on 3000"],
        never: &["'ports'"],
        ..BASE
    },
    Row {
        n: 168,
        args: &["portview", "node"],
        says: &["processes named node: proc by node"],
        never: &["'ports'"],
        ..BASE
    },
    // F. Bare forms
    Row {
        n: 180,
        args: &["3000"],
        says: &["port 3000: proc on :3000; PID 3000: proc on 3000"],
        ..BASE
    },
    Row {
        n: 181,
        args: &["node"],
        says: &["processes named node: proc by node"],
        never: &["'orphans'"],
        ..BASE
    },
];

/// The keys a failing document may carry (R5): a hint stays in the `error`
/// text
const ERROR_KEYS: [&str; 9] = [
    "action",
    "success",
    "error",
    "exit_code",
    "reason",
    "needs_confirmation",
    "processes",
    "not_found",
    "ruled_out_by",
];

/// Names a tip must never take as a JSON key: a machine-readable "did you
/// mean" invites a script to run the guessed reading
const HINT_KEYS: [&str; 5] = ["hint", "tip", "try", "suggestion", "did_you_mean"];

/// A process the test owns, killed and reaped on drop
struct Owned {
    child: Child,
    port: u16,
    dir: tempfile::TempDir,
}

impl Owned {
    fn start() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let mut child = std::process::Command::new(built::example("listener"))
            .current_dir(dir.path())
            .stdout(Stdio::piped())
            .stdin(Stdio::null())
            .spawn()
            .expect("spawn the listener example");
        // the listener prints `PORT <n>` once it is up
        let mut line = String::new();
        BufReader::new(child.stdout.take().unwrap())
            .read_line(&mut line)
            .unwrap();
        let port = line
            .strip_prefix("PORT ")
            .expect("the listener prints PORT <n>")
            .trim()
            .parse()
            .unwrap();
        Owned { child, port, dir }
    }
}

impl Drop for Owned {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn proc_cmd() -> Command {
    let mut cmd = Command::cargo_bin("proc").unwrap();
    cmd.env("NO_COLOR", "1").write_stdin("");
    cmd
}

/// Whether proc finds no process with this PID and nothing listening on this
/// port: both lookups exit 2 (not found)
fn is_gone(n: u16) -> bool {
    let exit = |args: [String; 2]| {
        proc_cmd()
            .args(args)
            .arg("--json")
            .output()
            .unwrap()
            .status
            .code()
    };
    exit(["on".to_string(), format!(":{n}")]) == Some(2)
        && exit(["info".to_string(), n.to_string()]) == Some(2)
}

/// A number up to 65535 that is no live PID and has nothing listening, found
/// by asking proc, and retried until both are true
fn gone() -> u16 {
    (60_000..=65_535)
        .find(|n| is_gone(*n))
        .expect("a number that is no PID and no listening port")
}

/// The placeholders a row's text holds, filled in
struct Fill {
    owned: Option<Owned>,
    gone: Option<u16>,
}

impl Fill {
    fn for_row(row: &Row) -> Self {
        let text: Vec<&str> = row.args.iter().chain(row.says).copied().collect();
        let has = |p: &str| text.iter().any(|t| t.contains(p));
        let owned = ["{pid}", "{port}", "{name}", "{dir}"]
            .iter()
            .any(|p| has(p))
            .then(Owned::start);
        let gone = has("{gone}").then(gone);
        Fill { owned, gone }
    }

    fn text(&self, text: &str) -> String {
        let mut text = text.to_string();
        if let Some(owned) = &self.owned {
            text = text
                .replace("{pid}", &owned.child.id().to_string())
                .replace("{port}", &owned.port.to_string())
                .replace("{name}", "listener")
                .replace("{dir}", &owned.dir.path().to_string_lossy());
        }
        if let Some(n) = self.gone {
            text = text.replace("{gone}", &n.to_string());
        }
        text
    }
}

/// Every key of a document, at every depth
fn keys(json: &Value, found: &mut Vec<String>) {
    match json {
        Value::Object(map) => {
            for (key, value) in map {
                found.push(key.clone());
                keys(value, found);
            }
        }
        Value::Array(items) => items.iter().for_each(|item| keys(item, found)),
        _ => {}
    }
}

/// The `Usage:` line clap printed: the subcommand's own for a known command, the
/// top-level one for a word that is none
fn check_usage(row: &Row, stderr: &str) {
    let shown = format!("proc {}", row.args.join(" "));
    let line = stderr
        .lines()
        .find(|line| line.starts_with("Usage:"))
        .unwrap_or_default();
    let expected = match plain_usage(row.args[0]) {
        Some(own) => own,
        // clap names the program after argv[0]'s file name: `proc.exe` on Windows
        None => format!("Usage: proc{} [COMMAND]", std::env::consts::EXE_SUFFIX),
    };
    assert_eq!(line, expected, "{shown}: {stderr}");
}

/// Run one row, human and `--json`
fn run_row(row: &Row) {
    let fill = Fill::for_row(row);
    let args: Vec<String> = row.args.iter().map(|arg| fill.text(arg)).collect();
    let says: Vec<String> = row.says.iter().map(|text| fill.text(text)).collect();
    let shown = format!("row {}: proc {}", row.n, args.join(" "));
    let exit = match row.windows_exit {
        Some(windows) if cfg!(windows) => windows,
        _ => row.exit,
    };

    // human: the tip in stderr, under the command's own Usage line
    let out = proc_cmd().args(&args).output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(exit), "{shown}: {stderr}");
    check_usage(row, &stderr);
    for fragment in &says {
        assert!(
            stderr.contains(fragment),
            "{shown} says {fragment:?}: {stderr}"
        );
    }
    for fragment in row.never {
        assert!(
            !stderr.contains(fragment),
            "{shown} must not say {fragment:?}: {stderr}"
        );
    }
    for fragment in row.note {
        let note = stderr.lines().find(|line| line.starts_with("note:"));
        assert!(
            note.is_some_and(|line| line.contains(fragment)),
            "{shown}: the note must say {fragment:?}: {stderr}"
        );
    }

    // --json: the same words in `error`, and the note is human output only
    let out = proc_cmd().args(&args).arg("--json").output().unwrap();
    assert_eq!(out.status.code(), Some(exit), "{shown} --json");
    let json: Value = serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|e| panic!("{shown} --json: not one JSON document: {e}"));
    let args_ref: Vec<&str> = args.iter().map(String::as_str).collect();
    contract::check(&json, exit, &args_ref);
    if let Some(reason) = row.reason {
        assert_eq!(json["reason"], reason, "{shown}: {json}");
    }
    let error = json["error"].as_str().unwrap_or_default();
    for fragment in &says {
        assert!(
            error.contains(fragment),
            "{shown} says {fragment:?}: {json}"
        );
    }
    for fragment in row.never {
        assert!(
            !error.contains(fragment),
            "{shown} must not say {fragment:?}: {json}"
        );
    }
    for fragment in row.note {
        assert!(
            !json.to_string().contains(fragment),
            "{shown}: a note is human output only: {json}"
        );
    }

    // R5: a tip is text in `error`, never a key a script could act on
    let mut found = Vec::new();
    keys(&json, &mut found);
    for key in &found {
        assert!(!HINT_KEYS.contains(&key.as_str()), "{shown}: key {key}");
        if exit != 0 {
            assert!(ERROR_KEYS.contains(&key.as_str()), "{shown}: key {key}");
        }
    }
}

#[test]
fn every_guess_gets_its_answer() {
    for row in ROWS {
        run_row(row);
    }
}

/// Whether a row exercises a table entry
fn row_uses(typed: &Typed, row: &Row) -> bool {
    let first = row.args[0];
    let mentions = |word: &str| row.args.iter().any(|arg| arg.contains(word));
    match typed {
        Typed::Verb(verb) => first == *verb,
        Typed::Flag { cmd, flag } => first == *cmd && mentions(flag),
        Typed::Value { cmd, flag, value } => first == *cmd && mentions(flag) && mentions(value),
        Typed::Extra { cmd, shape } => {
            first == *cmd && row.args[1..].iter().any(|arg| shape_of(arg) == *shape)
        }
        Typed::NoTarget { alias } => row.args == [*alias],
        Typed::Bare(shape) => {
            Cli::command().find_subcommand(first).is_none()
                && row.args.len() == 1
                && shape_of(first) == *shape
        }
        Typed::Target(_) | Typed::Name(_) => false,
    }
}

/// A dead entry fails: every spelling the table answers has a row
#[test]
fn every_table_entry_has_a_row() {
    for guess in GUESSES {
        // a row is not required for what the rows of later changes cover
        if matches!(guess.typed, Typed::Target(_) | Typed::Name(_)) {
            continue;
        }
        assert!(
            ROWS.iter().any(|row| row_uses(&guess.typed, row)),
            "no row for {:?} ({})",
            guess.typed,
            guess.from
        );
    }
}

/// When someone adds `find`, `who` or `htop` as a command, the test fails until
/// the row moves to its new answer
#[test]
fn a_new_name_does_not_take_a_guessed_spelling() {
    let cli = Cli::command();
    for guess in GUESSES {
        if let Typed::Verb(verb) = guess.typed {
            assert!(
                cli.find_subcommand(verb).is_none(),
                "{verb} is a command now: move its row to its new answer"
            );
        }
    }
}
