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
//!   directory, as in `flags.rs`. A row that uses `{port}` gets a listener
//!   whose port no process has as its PID, so that the two readings of the
//!   number are what the row set up
//! - `{gone}`, `{gone2}`: two different numbers up to 65535 that no process has
//!   as its PID and nothing listens on, picked at run time by asking proc
//!   itself. A row about "nothing listens" or "no such PID" never writes 3000
//!   or 4000: those are real dev ports and PIDs on a developer's machine
//!
//! Every row that names a command that changes processes carries `--dry-run`.
//! A tip row fails while parsing, so no process is touched. A number typed
//! where a command goes (`proc 3000`) reads the port table and looks the PID up,
//! both read-only, to name the reading the machine has.

mod built;
mod contract;
mod stand_in;

use assert_cmd::Command;
use clap::CommandFactory;
use proc_cli::cli::Cli;
use proc_cli::core::guesses::{plain_usage, shape_of, Answer, Shape, Typed, GUESSES};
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
    /// Whether clap's message carries a `Usage:` block, which proc swaps for the
    /// command's own. A flag with no value (`ports -n`) has none to swap
    usage: bool,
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
    usage: true,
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
        n: 20, // tldr's long spelling of -k
        args: &["fuser", "--kill", "3000/tcp"],
        says: &["what holds port 3000, killed and checked free: proc free :3000"],
        never: &["'unstick'", "'for'"],
        ..BASE
    },
    Row {
        n: 20, // -v is a flag fuser's page has
        args: &["fuser", "-v", "-k", "3000/tcp"],
        says: &["what holds port 3000, killed and checked free: proc free :3000"],
        never: &["'unstick'", "'for'"],
        ..BASE
    },
    Row {
        n: 21, // and -v alone reads
        args: &["fuser", "--verbose", "3000/tcp"],
        says: &["what holds port 3000: proc on :3000"],
        never: &["'unstick'", "'for'", "proc free"],
        ..BASE
    },
    Row {
        n: 20, // a signal is a flag the entry does not read: HUP must not end in KILL
        args: &["fuser", "-k", "-HUP", "3000/tcp"],
        never: &["tip:", "Try:", "proc free", "proc on"],
        ..BASE
    },
    Row {
        n: 20,
        args: &["fuser", "-k", "-TERM", "3000/tcp"],
        never: &["tip:", "Try:", "proc free", "proc on"],
        ..BASE
    },
    Row {
        n: 20, // -s is fuser's silent flag, not read
        args: &["fuser", "-k", "-s", "3000/tcp"],
        never: &["tip:", "Try:", "proc free", "proc on"],
        ..BASE
    },
    Row {
        n: 21, // another flag with no -k: no reading either
        args: &["fuser", "-n", "tcp", "3000/tcp"],
        never: &["tip:", "Try:", "proc free", "proc on"],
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
        n: 22, // a flag kill-port does not have on its page: no tip
        args: &["kill-port", "3000", "--verbose"],
        never: &["tip:", "Try:", "proc free"],
        ..BASE
    },
    Row {
        n: 24, // the value attached to the flag reads as it does apart
        args: &["kill-port", "3000", "--method=udp"],
        says: &["proc free :3000; proc sees TCP ports only"],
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
        args: &["who", "{gone}"],
        says: &["port {gone}: proc on :{gone}; PID {gone}: proc on {gone}"],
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
        args: &["portview", "{gone}"],
        says: &["port {gone}: proc on :{gone}; PID {gone}: proc on {gone}"],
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
        args: &["{gone}"],
        says: &["port {gone}: proc on :{gone}; PID {gone}: proc on {gone}"],
        ..BASE
    },
    Row {
        n: 181,
        args: &["node"],
        says: &["processes named node: proc by node"],
        never: &["'orphans'"],
        ..BASE
    },
    // Flags and values borrowed from other tools. A. Free a port, kill what
    // is on a port
    Row {
        n: 8,
        args: &["kill", "--port", "3000", "--dry-run"],
        says: &["a port is a target, written :3000: proc kill :3000"],
        never: &["'--sort'"],
        ..BASE
    },
    Row {
        n: 8, // the `=` form
        args: &["kill", "--port=3000", "--dry-run"],
        says: &["a port is a target, written :3000: proc kill :3000"],
        never: &["'--sort'"],
        ..BASE
    },
    Row {
        n: 8, // a port that is a real one on this machine
        args: &["kill", "--port", "{port}", "--dry-run"],
        says: &["a port is a target, written :{port}: proc kill :{port}"],
        never: &["'--sort'"],
        ..BASE
    },
    Row {
        n: 8, // a UDP spelling: proc sees TCP ports only
        args: &["kill", "--port", "53/udp", "--dry-run"],
        says: &["proc kill :53; proc sees TCP ports only"],
        ..BASE
    },
    Row {
        n: 8, // no value to read: no tip, and not clap's wrong one
        args: &["kill", "--port", "--dry-run"],
        never: &["tip:", "Try:", "did you mean"],
        ..BASE
    },
    Row {
        n: 8, // a value that is no port
        args: &["kill", "--port", "http", "--dry-run"],
        never: &["tip:", "Try:", "did you mean"],
        ..BASE
    },
    Row {
        n: 9,
        args: &["kill", "-p", "3000", "--dry-run"],
        says: &["proc takes the target itself: PID 3000 is 3000, port 3000 is :3000"],
        never: &["'--pid'"],
        ..BASE
    },
    Row {
        n: 9, // a number above every port is a PID
        args: &["kill", "-p", "99999", "--dry-run"],
        says: &["a PID is a target, the number itself: proc kill 99999"],
        ..BASE
    },
    Row {
        n: 9, // a port spelling
        args: &["kill", "-p", ":3000", "--dry-run"],
        says: &["a port is a target, written :3000: proc kill :3000"],
        ..BASE
    },
    Row {
        n: 9, // a name has no reading here
        args: &["kill", "-p", "node", "--dry-run"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    Row {
        n: 10,
        args: &["kill", "--pid", "1", "--dry-run"],
        says: &["a PID is a target, the number itself: proc kill 1"],
        never: &["'--cmd'"],
        ..BASE
    },
    Row {
        n: 10, // a port is no PID
        args: &["kill", "--pid", ":3000", "--dry-run"],
        never: &["tip:", "Try:", "'--cmd'"],
        ..BASE
    },
    Row {
        n: 14,
        args: &["free", "-k", "3000/tcp", "--dry-run"],
        says: &["free always kills what holds the port, like fuser -k: proc free :3000"],
        ..BASE
    },
    Row {
        n: 15,
        args: &["free", "--port", "3000", "--dry-run"],
        says: &["a port is a target, written :3000: proc free :3000"],
        never: &["'--sort'"],
        ..BASE
    },
    // B. What is on a port, who holds it
    Row {
        n: 34,
        args: &["on", "--port", "3000"],
        says: &["a port is a target, written :3000: proc on :3000"],
        never: &["'--sort'"],
        ..BASE
    },
    // `-i` is `--in`, a directory: a port-shaped value replaces the filter hint
    Row {
        n: 35,
        args: &["on", "-i", ":3000"],
        says: &["-i is --in, a directory; lsof -i :3000 is proc on :3000"],
        never: &["filters the targets"],
        ..BASE
    },
    Row {
        n: 35, // another port spelling
        args: &["on", "-i", "tcp:8080"],
        says: &["-i is --in, a directory; lsof -i :8080 is proc on :8080"],
        never: &["filters the targets"],
        ..BASE
    },
    Row {
        n: 35, // UDP: proc sees TCP ports only
        args: &["on", "-i", "udp:53"],
        says: &["lsof -i :53 is proc on :53; proc sees TCP ports only"],
        never: &["filters the targets"],
        ..BASE
    },
    Row {
        n: 35, // a directory is a directory: the filter hint stays
        args: &["on", "-i", "src"],
        says: &["on needs at least one target; --in filters the targets, it doesn't select them"],
        never: &["lsof"],
        ..BASE
    },
    Row {
        n: 36,
        args: &["on", "-i", ":3000", "-t"],
        says: &["-i is --in, a directory; lsof -t -i :3000 is proc on :3000 (the PIDs are in its --json)"],
        never: &["filters the targets"],
        ..BASE
    },
    Row {
        n: 36, // `-t` first
        args: &["on", "-t", "-i", ":3000"],
        says: &["-i is --in, a directory; lsof -t -i :3000 is proc on :3000 (the PIDs are in its --json)"],
        ..BASE
    },
    Row {
        n: 36, // a directory with a flag proc has not: no tip
        args: &["on", "-i", "src", "-t"],
        never: &["tip:", "Try:", "lsof"],
        ..BASE
    },
    Row {
        n: 58,
        args: &["ports", "--port", "3000"],
        says: &["one port is a target: proc on :3000"],
        never: &["'--sort'"],
        ..BASE
    },
    Row {
        n: 59,
        args: &["ports", "-tlnp"],
        says: &["proc ports already lists listening TCP ports, as numbers, with their process (ss -tlnp)"],
        ..BASE
    },
    Row {
        n: 61,
        args: &["ports", "--listening"],
        says: &["every port proc ports lists is a listening port: proc ports"],
        ..BASE
    },
    Row {
        n: 62,
        args: &["ports", "--tcp"],
        says: &["proc ports lists TCP ports only: proc ports"],
        ..BASE
    },
    Row {
        n: 63,
        args: &["ports", "-a"],
        says: &["every port proc ports lists is a listening port: proc ports"],
        ..BASE
    },
    Row {
        n: 64,
        args: &["ports", "-n"],
        says: &["-n is --limit here; ports are always shown as numbers: proc ports"],
        usage: false,
        ..BASE
    },
    Row {
        n: 64, // `-n` with its value is proc's own: a later typo still gets its tip
        args: &["ports", "-n", "5", "--jsn"],
        says: &["did you mean '--json'?"],
        never: &["--limit here"],
        ..BASE
    },
    Row {
        n: 65,
        args: &["list", "--port", "3000"],
        says: &["list has no port filter; what is on port 3000: proc on :3000"],
        never: &["'--sort'"],
        ..BASE
    },
    Row {
        n: 66,
        args: &["list", "--port", "5000"],
        says: &["list has no port filter; what is on port 5000: proc on :5000"],
        never: &["'--sort'"],
        ..BASE
    },
    Row {
        n: 68,
        args: &["list", "--pid", "1"],
        says: &["a PID is a target: proc info 1"],
        never: &["'--cmd'", "--wide"],
        ..BASE
    },
    Row {
        n: 68, // a name is no PID: no tip
        args: &["list", "--pid", "node"],
        never: &["tip:", "Try:", "'--cmd'"],
        ..BASE
    },
    Row {
        n: 69,
        args: &["list", "--listening"],
        says: &["the listening ports: proc ports"],
        ..BASE
    },
    Row {
        n: 70,
        args: &["by", "--port", "3000"],
        says: &["by has no port filter; what is on port 3000: proc on :3000"],
        never: &["'--sort'"],
        ..BASE
    },
    Row {
        n: 70, // by: the other two spellings of rows 68 and 69
        args: &["by", "--pid", "1"],
        says: &["a PID is a target: proc info 1"],
        never: &["'--cmd'"],
        ..BASE
    },
    Row {
        n: 70,
        args: &["by", "--listening"],
        says: &["the listening ports: proc ports"],
        ..BASE
    },
    Row {
        n: 72,
        args: &["ps", "--pid", "1"],
        says: &["a PID is a target: proc info 1"],
        never: &["'--cmd'"],
        ..BASE
    },
    Row {
        n: 72,
        args: &["ps", "--port", "3000"],
        says: &["ps has no port filter; what is on port 3000: proc on :3000"],
        never: &["'--sort'"],
        ..BASE
    },
    // `--port` is distance 1 from `--sort`, which the gate keeps: the table
    // answers first (preflight F8)
    Row {
        n: 65,
        args: &["in", "--port", "3000"],
        says: &["in has no port filter; what is on port 3000: proc on :3000"],
        never: &["'--sort'"],
        ..BASE
    },
    Row {
        n: 65,
        args: &["for", "--port", "3000"],
        says: &["for has no port filter; what is on port 3000: proc on :3000"],
        never: &["'--sort'"],
        ..BASE
    },
    Row {
        n: 65,
        args: &["watch", "--port", "3000"],
        says: &["watch has no port filter; what is on port 3000: proc on :3000"],
        never: &["'--sort'"],
        ..BASE
    },
    Row {
        n: 65,
        args: &["top", "--port", "3000"],
        says: &["watch has no port filter; what is on port 3000: proc on :3000"],
        never: &["'--sort'"],
        ..BASE
    },
    Row {
        n: 65, // no value to read: no tip beats a wrong tip
        args: &["watch", "--port"],
        never: &["tip:", "Try:", "'--sort'", "did you mean"],
        ..BASE
    },
    // C. Kill by name
    Row {
        n: 73,
        args: &["kill", "--name", "node", "--dry-run"],
        says: &["a name is a target: proc kill node (--by node only narrows other targets)"],
        ..BASE
    },
    Row {
        n: 74,
        args: &["list", "--name", "node"],
        says: &["a name is a target: proc list node"],
        ..BASE
    },
    Row {
        n: 75,
        args: &["by", "--name", "node"],
        says: &["a name is a target: proc by node"],
        ..BASE
    },
    Row {
        n: 75, // the `=` form
        args: &["by", "--name=node"],
        says: &["a name is a target: proc by node"],
        ..BASE
    },
    Row {
        n: 76, // unchanged: the filter does not select
        args: &["kill", "--by", "node", "--dry-run"],
        says: &["kill needs at least one target; --by filters the targets, it doesn't select them"],
        ..BASE
    },
    Row {
        n: 77,
        args: &["kill", "--all", "node", "--dry-run"],
        says: &["a name already matches every process named node: proc kill node --dry-run lists them"],
        ..BASE
    },
    Row {
        n: 78,
        args: &["kill", "-f", "node", "--dry-run"],
        says: &["matching the whole command line (pkill -f) is --cmd in proc: proc kill node --cmd"],
        ..BASE
    },
    Row {
        n: 78, // the name before the flag
        args: &["kill", "node", "-f", "--dry-run"],
        says: &["matching the whole command line (pkill -f) is --cmd in proc: proc kill node --cmd"],
        ..BASE
    },
    Row {
        n: 79,
        args: &["kill", "-f", "node", "--cmd", "--dry-run"],
        says: &["matching the whole command line (pkill -f) is --cmd, which you gave too: proc kill node --cmd"],
        ..BASE
    },
    Row {
        n: 80,
        args: &["by", "-f", "node"],
        says: &["matching the whole command line (pgrep -f) is --cmd in proc: proc by node --cmd"],
        ..BASE
    },
    // D. Signals
    Row {
        n: 92,
        args: &["kill", "-KILL", "node", "--dry-run"],
        says: &["proc kill always sends KILL: proc kill node"],
        ..BASE
    },
    Row {
        n: 93,
        args: &["kill", "-s", "KILL", "node", "--dry-run"],
        says: &["--signal takes only KILL, and proc kill always sends KILL: proc kill node"],
        never: &["'--yes'"],
        ..BASE
    },
    Row {
        n: 94,
        args: &["kill", "-s", "9", "node", "--dry-run"],
        says: &["--signal takes only KILL, and proc kill always sends KILL: proc kill node"],
        never: &["'--yes'"],
        ..BASE
    },
    Row {
        n: 94, // the target before the flag
        args: &["kill", "node", "-s", "9", "--dry-run"],
        says: &["--signal takes only KILL, and proc kill always sends KILL: proc kill node"],
        ..BASE
    },
    Row {
        n: 94, // no target to name
        args: &["kill", "-s", "9", "--dry-run"],
        never: &["tip:", "Try:", "'--yes'"],
        ..BASE
    },
    // `kill -9` and `kill --signal KILL` run, and say what they do: proc kill
    // always sends KILL. Any other signal is refused with proc's spelling
    Row {
        n: 90,
        args: &["kill", "-9", "{name}", "--dry-run"],
        note: &["proc kill always sends KILL (signal 9); -9 changes nothing"],
        ..WORKS
    },
    Row {
        n: 90, // the target before the flag
        args: &["kill", "{name}", "-9", "--dry-run"],
        note: &["proc kill always sends KILL (signal 9); -9 changes nothing"],
        ..WORKS
    },
    Row {
        n: 90, // in a cluster of short flags
        args: &["kill", "-9y", "{name}", "--dry-run"],
        note: &["proc kill always sends KILL (signal 9); -9 changes nothing"],
        ..WORKS
    },
    Row {
        n: 91, // the number is no PID: the note, then the hint of row 1
        args: &["kill", "-9", "{gone}", "--dry-run"],
        says: &["{gone} is a PID to proc; port {gone} would be :{gone}, and nothing listens on it either"],
        note: &["proc kill always sends KILL (signal 9); -9 changes nothing"],
        ..NOT_FOUND
    },
    Row {
        n: 95,
        args: &["kill", "--signal", "9", "{name}", "--dry-run"],
        note: &["signal 9 is KILL, which proc kill always sends"],
        ..WORKS
    },
    Row {
        n: 96,
        args: &["kill", "{name}", "--signal", "9", "--dry-run"],
        note: &["signal 9 is KILL, which proc kill always sends"],
        ..WORKS
    },
    Row {
        n: 96, // the value attached
        args: &["kill", "{name}", "--signal=9", "--dry-run"],
        note: &["signal 9 is KILL, which proc kill always sends"],
        ..WORKS
    },
    Row {
        n: 97,
        args: &["kill", "--signal", "KILL", "{name}", "--dry-run"],
        note: &["proc kill always sends KILL; --signal KILL changes nothing"],
        ..WORKS
    },
    Row {
        n: 98,
        args: &["kill", "{name}", "--signal", "KILL", "--dry-run"],
        note: &["proc kill always sends KILL; --signal KILL changes nothing"],
        ..WORKS
    },
    Row {
        n: 98, // with SIG, as typed
        args: &["kill", "{name}", "--signal", "SIGKILL", "--dry-run"],
        note: &["proc kill always sends KILL; --signal SIGKILL changes nothing"],
        ..WORKS
    },
    Row {
        n: 98, // lower case, as typed
        args: &["kill", "{name}", "--signal", "kill", "--dry-run"],
        note: &["proc kill always sends KILL; --signal kill changes nothing"],
        ..WORKS
    },
    Row {
        n: 99,
        args: &["kill", "--signal", "TERM", "{name}", "--dry-run"],
        says: &["proc kill always sends KILL; TERM is proc stop {name} (or proc kill {name} --graceful)"],
        never: &["note:", "tip:", "Try:"],
        ..INVALID
    },
    Row {
        n: 99, // the target first, and the value as typed
        args: &["kill", "{name}", "--signal", "sigterm", "--dry-run"],
        says: &["proc kill always sends KILL; sigterm is proc stop {name} (or proc kill {name} --graceful)"],
        never: &["note:"],
        ..INVALID
    },
    Row {
        n: 99, // the number of TERM
        args: &["kill", "--signal", "15", "{name}", "--dry-run"],
        says: &["proc kill always sends KILL; 15 is proc stop {name} (or proc kill {name} --graceful)"],
        never: &["note:"],
        ..INVALID
    },
    Row {
        n: 99, // each target, quoted as a shell needs it
        args: &["kill", "--signal", "TERM", "{name}", "my app", "--dry-run"],
        says: &["TERM is proc stop {name} 'my app' (or proc kill {name} 'my app' --graceful)"],
        ..INVALID
    },
    Row {
        n: 99, // another signal: no spelling of it, and none that ends in KILL
        args: &["kill", "--signal", "HUP", "{name}", "--dry-run"],
        says: &["Invalid input: proc kill always sends KILL"],
        never: &["note:", "--graceful", "stop", "-S", "proc freeze"],
        ..INVALID
    },
    Row {
        n: 99, // a number every Unix shares: the same
        args: &["kill", "--signal", "2", "{name}", "--dry-run"],
        says: &["Invalid input: proc kill always sends KILL"],
        never: &["note:", "--graceful", "stop", "-S", "proc freeze"],
        ..INVALID
    },
    Row {
        n: 99, // STOP is freeze, as `kill -s STOP` says
        args: &["kill", "--signal", "STOP", "{name}", "--dry-run"],
        says: &["proc kill always sends KILL; pausing is freeze: proc freeze {name} (proc thaw {name} resumes)"],
        never: &["note:", "--graceful", "proc stop", "-S"],
        ..INVALID
    },
    Row {
        n: 99, // in any case, with SIG
        args: &["kill", "{name}", "--signal", "sigstop", "--dry-run"],
        says: &["proc kill always sends KILL; pausing is freeze: proc freeze {name} (proc thaw {name} resumes)"],
        never: &["note:", "--graceful", "proc stop", "-S"],
        ..INVALID
    },
    Row {
        n: 99, // CONT is thaw
        args: &["kill", "--signal", "CONT", "{name}", "--dry-run"],
        says: &["proc kill always sends KILL; resuming is thaw: proc thaw {name}"],
        never: &["note:", "--graceful", "proc stop", "-S"],
        ..INVALID
    },
    Row {
        n: 99, // a number stop does not take: no spelling of it
        args: &["kill", "--signal", "10", "{name}", "--dry-run"],
        says: &["Invalid input: proc kill always sends KILL"],
        never: &["note:", "stop", "-S", "--graceful"],
        ..INVALID
    },
    Row {
        n: 99, // a name no signal has
        args: &["kill", "--signal", "FOO", "{name}", "--dry-run"],
        says: &["Invalid input: proc kill always sends KILL"],
        never: &["note:", "stop", "-S", "--graceful"],
        ..INVALID
    },
    Row {
        n: 99, // 09 is not 9: refused, and stop takes no number
        args: &["kill", "--signal", "09", "{name}", "--dry-run"],
        says: &["Invalid input: proc kill always sends KILL"],
        never: &["note:", "stop", "-S", "--graceful"],
        ..INVALID
    },
    Row {
        n: 99, // refused before the note of -9
        args: &["kill", "-9", "--signal", "TERM", "{name}", "--dry-run"],
        says: &["proc kill always sends KILL; TERM is proc stop {name}"],
        never: &["note:"],
        ..INVALID
    },
    Row {
        n: 100, // the control: --graceful says nothing
        args: &["kill", "-g", "{name}", "--dry-run"],
        never: &["note:"],
        ..WORKS
    },
    Row {
        n: 101,
        args: &["kill", "--force", "node", "--dry-run"],
        says: &["proc kill always forces (KILL): proc kill node"],
        ..BASE
    },
    Row {
        n: 102,
        args: &["stop", "--force", "node", "--dry-run"],
        says: &["stop already forces: KILL follows after --timeout (10 s); KILL now is proc kill node, sooner is --timeout 2"],
        ..BASE
    },
    Row {
        n: 103,
        args: &["stop", "-9", "node", "--dry-run"],
        says: &["stop sends TERM, then KILL after --timeout; KILL now is proc kill node"],
        ..BASE
    },
    // `stop --signal 9`: the numbers every Unix shares are taken, and the note
    // names the signal; Windows has no signals at all
    Row {
        n: 104, // the number is no PID: the note, then the hint of row 1
        args: &["stop", "{gone}", "--signal", "9", "--dry-run"],
        says: &["{gone} is a PID to proc; port {gone} would be :{gone}, and nothing listens on it either"],
        note: &["signal 9 is KILL; proc writes it --signal KILL"],
        windows_exit: Some(4),
        ..NOT_FOUND
    },
    Row {
        n: 105,
        args: &["stop", "{pid}", "-S", "9", "--dry-run"],
        note: &["signal 9 is KILL; proc writes it --signal KILL"],
        windows_exit: Some(4),
        ..WORKS
    },
    Row {
        n: 105, // the other numbers, each with its own name
        args: &["stop", "--signal=2", "{pid}", "--dry-run"],
        note: &["signal 2 is INT; proc writes it --signal INT"],
        windows_exit: Some(4),
        ..WORKS
    },
    Row {
        n: 105,
        args: &["stop", "{pid}", "--signal", "15", "--dry-run"],
        note: &["signal 15 is TERM; proc writes it --signal TERM"],
        windows_exit: Some(4),
        ..WORKS
    },
    Row {
        n: 106, // the controls: a name says nothing
        args: &["stop", "{pid}", "--signal", "KILL", "--dry-run"],
        never: &["note:"],
        windows_exit: Some(4),
        ..WORKS
    },
    Row {
        n: 107,
        args: &["stop", "{pid}", "-S", "SIGKILL", "--dry-run"],
        never: &["note:"],
        windows_exit: Some(4),
        ..WORKS
    },
    Row {
        n: 108, // a signal that doesn't usually end a process: stop still does
        args: &["stop", "{pid}", "--signal", "HUP", "--dry-run"],
        note: &["stop --signal HUP still stops the process: if it is running 10s after HUP, it is force-killed (SIGKILL)"],
        windows_exit: Some(4),
        ..WORKS
    },
    Row {
        n: 108,
        args: &["stop", "{pid}", "--signal", "INT", "--dry-run"],
        never: &["note:"],
        windows_exit: Some(4),
        ..WORKS
    },
    Row {
        n: 109,
        args: &["stop", "{pid}", "--signal", "SIGTERM", "--dry-run"],
        never: &["note:"],
        windows_exit: Some(4),
        ..WORKS
    },
    Row {
        n: 110,
        args: &["stop", "{pid}", "--dry-run"],
        never: &["note:"],
        ..WORKS
    },
    Row {
        n: 111,
        args: &["stop", "node", "-s", "TERM", "--dry-run"],
        says: &["the signal flag is -S (--signal): proc stop node -S TERM"],
        never: &["'--yes'"],
        ..BASE
    },
    Row {
        n: 111, // no signal to carry over
        args: &["stop", "node", "-s"],
        never: &["tip:", "Try:", "'--yes'"],
        ..BASE
    },
    // E. List, filter, monitor
    Row {
        n: 118,
        args: &["ps", "-ef"],
        says: &["proc ps already lists every process, like ps -ef"],
        ..BASE
    },
    Row {
        n: 119,
        args: &["ps", "-e"],
        says: &["proc ps already lists every process, like ps -ef"],
        ..BASE
    },
    Row {
        n: 120,
        args: &["ps", "-A"],
        says: &["proc ps already lists every process, like ps -ef"],
        ..BASE
    },
    Row {
        n: 121,
        args: &["ps", "-ax"],
        says: &["proc ps already lists every process, like ps -ef"],
        ..BASE
    },
    Row {
        n: 121, // a longer cluster reads by the first flag clap refused
        args: &["ps", "-aux"],
        says: &["proc ps already lists every process, like ps -ef"],
        ..BASE
    },
    Row {
        n: 122, // proc has no user filter: clap's own message
        args: &["ps", "-u", "root"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    Row {
        n: 123,
        args: &["ps", "-C", "node"],
        says: &["processes named node, like ps -C: proc ps node"],
        ..BASE
    },
    Row {
        n: 124,
        args: &["list", "-ef"],
        says: &["proc list already lists every process"],
        never: &["like ps"],
        ..BASE
    },
    Row {
        n: 125,
        args: &["list", "-e"],
        says: &["proc list already lists every process"],
        never: &["like ps"],
        ..BASE
    },
    Row {
        n: 126,
        args: &["list", "-a"],
        says: &["proc list already lists every process"],
        never: &["like ps"],
        ..BASE
    },
    Row {
        n: 127,
        args: &["list", "--all"],
        says: &["proc list already lists every process"],
        never: &["like ps"],
        ..BASE
    },
    Row {
        n: 128,
        args: &["list", "-f"],
        says: &["full command lines (ps -f): proc list -v; matching them (pkill -f): --cmd"],
        ..BASE
    },
    Row {
        n: 129,
        args: &["list", "-u", "root"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    Row {
        n: 130,
        args: &["list", "--user", "root"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    Row {
        n: 133, // clap reads `-cpu` as the flag `-c`
        args: &["list", "--sort", "-cpu"],
        says: &["--sort cpu already puts the biggest first: proc list --sort cpu"],
        never: &["'--cmd'"],
        ..BASE
    },
    Row {
        n: 134, // unchanged: a real typo
        args: &["list", "--sort", "%cpu"],
        says: &["did you mean 'cpu'?"],
        usage: false,
        ..BASE
    },
    Row {
        n: 135, // unchanged: a real typo
        args: &["list", "--sort", "memory"],
        says: &["did you mean 'mem'?"],
        usage: false,
        ..BASE
    },
    Row {
        n: 136,
        args: &["list", "--sort", "rss"],
        says: &["mem is the resident memory, ps's rss: proc list --sort mem"],
        usage: false,
        ..BASE
    },
    Row {
        n: 136, // the `=` form
        args: &["list", "--sort=rss"],
        says: &["mem is the resident memory, ps's rss: proc list --sort mem"],
        usage: false,
        ..BASE
    },
    Row {
        n: 137, // clap lists the values, no tip
        args: &["list", "--sort", "time"],
        says: &["possible values"],
        never: &["tip:", "Try:"],
        usage: false,
        ..BASE
    },
    Row {
        n: 138,
        args: &["list", "--sort", "uptime"],
        says: &["possible values"],
        never: &["tip:", "Try:"],
        usage: false,
        ..BASE
    },
    Row {
        n: 139,
        args: &["list", "--top", "5"],
        says: &["the first 5 rows: proc list --limit 5 (-n 5)"],
        ..BASE
    },
    Row {
        n: 140,
        args: &["list", "--head", "5"],
        says: &["the first 5 rows: proc list --limit 5 (-n 5)"],
        ..BASE
    },
    Row {
        n: 140, // no number to carry over
        args: &["list", "--head"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    Row {
        n: 143,
        args: &["list", "--tree"],
        says: &["the process tree: proc tree"],
        ..BASE
    },
    Row {
        n: 147,
        args: &["info", "-p", "1"],
        says: &["a PID is a target: proc info 1"],
        ..BASE
    },
    Row {
        n: 153,
        args: &["top", "-p", "1"],
        says: &["a PID is a target: proc watch 1"],
        ..BASE
    },
    Row {
        n: 154, // clap refuses `-o`, and the value after it is read with it
        args: &["top", "-o", "cpu"],
        says: &["sorted by CPU: proc watch --sort cpu"],
        ..BASE
    },
    Row {
        n: 189, // macOS's `top -o mem` is a row since R9 (it was a plain line)
        args: &["top", "-o", "mem"],
        says: &["sorted by memory: proc watch --sort mem"],
        ..BASE
    },
    Row {
        n: 190, // a value the `-o` entry does not know: no tip
        args: &["top", "-o", "rsize"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    Row {
        n: 190,
        args: &["top", "-o", "+cpu"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    // A row that owns the flag but has nothing to read says nothing, rather
    // than a wrong tip: a flag with no value, or a word it cannot use
    Row {
        n: 8, // a flag the command does not have, before a flag the table reads
        args: &["kill", "--zzzzzz", "--port", "3000", "--dry-run"],
        never: &["tip:", "Try:", "did you mean"],
        ..BASE
    },
    Row {
        n: 14,
        args: &["free", "-k", "node", "--dry-run"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    Row {
        n: 58, // a port in the `:port` form
        args: &["ports", "--port", ":3000"],
        says: &["one port is a target: proc on :3000"],
        ..BASE
    },
    Row {
        n: 58,
        args: &["ports", "--port", "http"],
        never: &["tip:", "Try:", "'--sort'"],
        ..BASE
    },
    Row {
        n: 65, // a port in the `:port` form
        args: &["list", "--port", ":3000"],
        says: &["list has no port filter; what is on port 3000: proc on :3000"],
        ..BASE
    },
    Row {
        n: 73,
        args: &["kill", "--name", "--dry-run"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    Row {
        n: 77,
        args: &["kill", "--all", "--dry-run"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    Row {
        n: 78,
        args: &["kill", "-f", "--dry-run"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    Row {
        n: 92,
        args: &["kill", "-KILL", "--dry-run"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    Row {
        n: 101,
        args: &["kill", "--force", "--dry-run"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    Row {
        n: 102,
        args: &["stop", "--force", "--dry-run"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    Row {
        n: 103,
        args: &["stop", "-9", "--dry-run"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    Row {
        n: 111, // a signal and no target
        args: &["stop", "-s", "TERM", "--dry-run"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    Row {
        n: 123,
        args: &["ps", "-C"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    // Targets that match nothing (design section 5): a number or a port
    // spelled as another tool does says what it would be as a port. The exit
    // code (2) and the `reason` are what they were; the hint is in `error`
    Row {
        n: 1,
        args: &["kill", "{gone}", "--dry-run"],
        says: &[
            "{gone} is a PID to proc; port {gone} would be :{gone}, and nothing listens on it either",
            "Try: proc ports to list the ports in use",
        ],
        never: &["Try: proc list"],
        ..NOT_FOUND
    },
    Row {
        n: 1, // held: the number is a port and no PID, and a listener holds it
        args: &["kill", "{port}", "--dry-run"],
        says: &["{port} is a PID to proc; port {port} is :{port}, held by {name} (PID {pid}): proc on :{port}"],
        never: &["would be", "Try: proc list"],
        ..NOT_FOUND
    },
    Row {
        n: 2,
        args: &["kill", ":{gone}", "--dry-run"],
        says: &[
            "nothing listens on port {gone}",
            "Try: proc ports to list the ports in use",
        ],
        never: &["Try: proc list"],
        ..NOT_FOUND
    },
    Row {
        n: 3,
        args: &["kill", "{gone}/tcp", "--dry-run"],
        says: &["'{gone}/tcp' is a name to proc; port {gone} would be :{gone}, and nothing listens on it either"],
        never: &["Try: proc list"],
        ..NOT_FOUND
    },
    Row {
        n: 3, // held
        args: &["kill", "{port}/tcp", "--dry-run"],
        says: &["'{port}/tcp' is a name to proc; port {port} is :{port}, held by {name} (PID {pid}): proc on :{port}"],
        never: &["would be"],
        ..NOT_FOUND
    },
    Row {
        n: 4,
        args: &["kill", "tcp:{gone}", "--dry-run"],
        says: &["'tcp:{gone}' is a name to proc; port {gone} would be :{gone}, and nothing listens on it either"],
        ..NOT_FOUND
    },
    Row {
        n: 5,
        args: &["kill", "localhost:{gone}", "--dry-run"],
        says: &["'localhost:{gone}' is a name to proc; port {gone} would be :{gone}, on every address, and nothing listens on it either"],
        ..NOT_FOUND
    },
    Row {
        n: 6,
        args: &["kill", "{gone}", "{gone2}", "--dry-run"],
        says: &[
            "{gone} is a PID to proc; port {gone} would be :{gone}, and nothing listens on it either",
            "{gone2} is a PID to proc; port {gone2} would be :{gone2}, and nothing listens on it either",
            "Try: proc ports to list the ports in use",
        ],
        ..NOT_FOUND
    },
    Row {
        n: 7,
        args: &["kill", "3000-3005", "--dry-run"],
        says: &[
            "'3000-3005' is a name to proc; ports go one by one (:3000 :3001 ...), and proc ports --range 3000-3005 lists what holds them",
            "Try: proc ports to list the ports in use",
        ],
        ..NOT_FOUND
    },
    // free takes ports: its error names the port spelling, and stays exit 4
    Row {
        n: 11,
        args: &["free", "{gone}", "--dry-run"],
        says: &["proc free takes ports, written :{gone}: proc free :{gone} (got '{gone}'; PID {gone} is proc kill {gone})"],
        never: &["only works with port targets"],
        ..FREE
    },
    Row {
        n: 12, // proc's own spelling: unchanged
        args: &["free", ":{gone}", "--dry-run"],
        exit: 0,
        reason: None,
        never: &["proc free takes"],
        ..FREE
    },
    Row {
        n: 13,
        args: &["free", "{gone}/tcp", "--dry-run"],
        says: &["proc free takes ports, written :{gone}: proc free :{gone} (got '{gone}/tcp')"],
        never: &["only works with port targets"],
        ..FREE
    },
    Row {
        n: 13, // a host in front: still the one port
        args: &["free", "localhost:{gone}", "--dry-run"],
        says: &["proc free takes ports, written :{gone}: proc free :{gone} (got 'localhost:{gone}')"],
        ..FREE
    },
    Row {
        n: 16,
        args: &["free", "3000-3005", "--dry-run"],
        says: &["proc free takes each port: proc free :3000 :3001 ... (got '3000-3005'); proc ports --range 3000-3005 shows what holds them"],
        never: &["only works with port targets"],
        ..FREE
    },
    Row {
        n: 17,
        args: &["free", "{gone},{gone2}", "--dry-run"],
        says: &["proc free takes ports, written :{gone}: proc free :{gone} :{gone2}"],
        note: &["comma-separated targets are deprecated"],
        never: &["only works with port targets"],
        ..FREE
    },
    Row {
        n: 17, // a port among them: still the line that names each
        args: &["free", ":{gone}", "{gone2}", "--dry-run"],
        says: &["proc free takes ports, written :{gone2}: proc free :{gone} :{gone2}"],
        ..FREE
    },
    Row {
        n: 18, // a name: today's text
        args: &["free", "node", "--dry-run"],
        says: &["proc free only works with port targets (e.g. :3000), got 'node'. Use proc kill for processes."],
        never: &["proc free takes"],
        ..FREE
    },
    Row {
        n: 19,
        args: &["free", "all", "--dry-run"],
        says: &["proc free only works with port targets (e.g. :3000), got 'all'. Use proc kill for processes."],
        never: &["proc free takes"],
        ..FREE
    },
    Row {
        n: 19, // a number no port is: today's text
        args: &["free", "99999999", "--dry-run"],
        says: &["proc free only works with port targets (e.g. :3000), got '99999999'. Use proc kill for processes."],
        never: &["proc free takes"],
        ..FREE
    },
    // on: a PID that is a number, a name that spells a port
    Row {
        n: 30,
        args: &["on", "{gone}"],
        says: &[
            "{gone} is a PID to proc; port {gone} would be :{gone}, and nothing listens on it either",
            "Try: proc ports to list the ports in use",
        ],
        never: &["Try: proc list"],
        ..NOT_FOUND
    },
    Row {
        n: 30, // held
        args: &["on", "{port}"],
        says: &["{port} is a PID to proc; port {port} is :{port}, held by {name} (PID {pid}): proc on :{port}"],
        never: &["would be"],
        ..NOT_FOUND
    },
    Row {
        n: 31, // proc's own spelling: unchanged
        args: &["on", ":{gone}"],
        says: &["No process listening on port {gone}", "Try: proc ports"],
        never: &["nothing listens", "is a PID to proc"],
        ..NOT_FOUND
    },
    Row {
        n: 32,
        args: &["on", ":{gone2}"],
        says: &["No process listening on port {gone2}"],
        never: &["nothing listens", "is a PID to proc"],
        ..NOT_FOUND
    },
    Row {
        n: 33,
        args: &["on", "{gone}/tcp"],
        says: &["'{gone}/tcp' is a name to proc; port {gone} would be :{gone}, and nothing listens on it either"],
        ..NOT_FOUND
    },
    Row {
        n: 182,
        args: &[":", "{gone}"],
        says: &["{gone} is a PID to proc; port {gone} would be :{gone}, and nothing listens on it either"],
        ..NOT_FOUND
    },
    // one row for each command that takes a target
    Row {
        n: 1,
        args: &["stop", "{gone}", "--dry-run"],
        says: &["{gone} is a PID to proc; port {gone} would be :{gone}, and nothing listens on it either"],
        ..NOT_FOUND
    },
    Row {
        n: 1,
        args: &["freeze", "{gone}", "--dry-run"],
        says: &["{gone} is a PID to proc; port {gone} would be :{gone}, and nothing listens on it either"],
        windows_exit: Some(4),
        ..NOT_FOUND
    },
    Row {
        n: 1,
        args: &["thaw", "{gone}", "--dry-run"],
        says: &["{gone} is a PID to proc; port {gone} would be :{gone}, and nothing listens on it either"],
        windows_exit: Some(4),
        ..NOT_FOUND
    },
    Row {
        n: 1,
        args: &["wait", "{gone}"],
        says: &["{gone} is a PID to proc; port {gone} would be :{gone}, and nothing listens on it either"],
        ..NOT_FOUND
    },
    Row {
        n: 1,
        args: &["watch", "{gone}"],
        says: &["{gone} is a PID to proc; port {gone} would be :{gone}, and nothing listens on it either"],
        ..NOT_FOUND
    },
    Row {
        n: 1,
        args: &["unstick", "{gone}", "--dry-run"],
        says: &["{gone} is a PID to proc; port {gone} would be :{gone}, and nothing listens on it either"],
        ..NOT_FOUND
    },
    Row {
        n: 1,
        args: &["why", "{gone}"],
        says: &["{gone} is a PID to proc; port {gone} would be :{gone}, and nothing listens on it either"],
        ..NOT_FOUND
    },
    Row {
        n: 1,
        args: &["info", "{gone}"],
        says: &["{gone} is a PID to proc; port {gone} would be :{gone}, and nothing listens on it either"],
        ..NOT_FOUND
    },
    Row {
        n: 1, // `why` for several targets, none found
        args: &["why", "{gone}", "{gone2}"],
        says: &[
            "{gone} is a PID to proc; port {gone} would be :{gone}, and nothing listens on it either",
            "{gone2} is a PID to proc; port {gone2} would be :{gone2}, and nothing listens on it either",
        ],
        ..NOT_FOUND
    },
    // H. macOS habits (design 9.H, decided by R9). Only what a tool's tldr page
    // lists gets a tip; any other flag gets none
    Row {
        n: 194,
        args: &["ps", "-r"],
        says: &["by CPU, biggest first: proc ps --sort cpu"],
        ..BASE
    },
    Row {
        n: 195,
        args: &["ps", "-m"],
        says: &["by memory, biggest first: proc ps --sort mem"],
        never: &["'--cmd'"],
        ..BASE
    },
    Row {
        n: 198,
        args: &["ps", "-o", "ppid=", "-p", "1234"],
        says: &["the parent of PID 1234: proc info 1234 (the whole chain: proc why 1234)"],
        ..BASE
    },
    Row {
        n: 198, // another `-o` value (columns) is no row
        args: &["ps", "-o", "pid,comm"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    Row {
        n: 204,
        args: &["killall", "-i", "node", "--dry-run"],
        says: &["proc stop asks before it stops anything; -y skips the question: proc stop node"],
        ..BASE
    },
    Row {
        n: 206,
        args: &["killall", "-STOP", "node", "--dry-run"],
        says: &["pausing is freeze: proc freeze node (proc thaw node resumes)"],
        ..BASE
    },
    Row {
        n: 206,
        args: &["killall", "-SIGSTOP", "node", "--dry-run"],
        says: &["pausing is freeze: proc freeze node (proc thaw node resumes)"],
        ..BASE
    },
    Row {
        n: 206,
        args: &["pkill", "-STOP", "node", "--dry-run"],
        says: &["pausing is freeze: proc freeze node (proc thaw node resumes)"],
        ..BASE
    },
    Row {
        n: 207,
        args: &["killall", "-CONT", "node", "--dry-run"],
        says: &["resuming is thaw: proc thaw node"],
        ..BASE
    },
    Row {
        n: 207,
        args: &["killall", "-SIGCONT", "node", "--dry-run"],
        says: &["resuming is thaw: proc thaw node"],
        ..BASE
    },
    Row {
        n: 207,
        args: &["pkill", "-CONT", "node", "--dry-run"],
        says: &["resuming is thaw: proc thaw node"],
        ..BASE
    },
    Row {
        n: 265,
        args: &["killall", "-9", "node", "--dry-run"],
        says: &["every process named node, sent KILL like killall -9: proc kill node"],
        never: &["'--yes'"],
        ..BASE
    },
    Row {
        n: 265,
        args: &["killall", "-KILL", "node", "--dry-run"],
        says: &["every process named node, sent KILL like killall -KILL: proc kill node"],
        ..BASE
    },
    Row {
        n: 265,
        args: &["pkill", "-9", "node", "--dry-run"],
        says: &["every process named node, sent KILL like pkill -9: proc kill node"],
        ..BASE
    },
    Row {
        n: 265, // design 9.H's text: the user's own flags, in the order typed
        args: &["pkill", "-9", "-f", "node", "--dry-run"],
        says: &["node anywhere in the command line, sent KILL like pkill -9 -f: proc kill node --cmd"],
        ..BASE
    },
    Row {
        n: 265, // TERM and 15 give the text of row 27
        args: &["killall", "-15", "node", "--dry-run"],
        says: &["every process named node, sent TERM like killall: proc stop node (proc kill node sends KILL)"],
        ..BASE
    },
    Row {
        n: 265,
        args: &["killall", "-TERM", "node", "--dry-run"],
        says: &["every process named node, sent TERM like killall: proc stop node (proc kill node sends KILL)"],
        ..BASE
    },
    Row {
        n: 265, // and of row 28
        args: &["pkill", "-TERM", "node", "--dry-run"],
        says: &["every process named node, sent TERM like pkill: proc stop node (proc kill node sends KILL)"],
        ..BASE
    },
    Row {
        n: 266,
        args: &["kill", "-s", "STOP", "1234", "--dry-run"],
        says: &["pausing is freeze: proc freeze 1234 (proc thaw 1234 resumes)"],
        never: &["proc kill 1234"],
        ..BASE
    },
    Row {
        n: 266,
        args: &["kill", "-STOP", "1234", "--dry-run"],
        says: &["pausing is freeze: proc freeze 1234 (proc thaw 1234 resumes)"],
        never: &["proc kill 1234"],
        ..BASE
    },
    Row {
        n: 266,
        args: &["kill", "-SIGSTOP", "1234", "--dry-run"],
        says: &["pausing is freeze: proc freeze 1234 (proc thaw 1234 resumes)"],
        never: &["proc kill 1234"],
        ..BASE
    },
    Row {
        n: 266,
        args: &["kill", "-SIGCONT", "1234", "--dry-run"],
        says: &["resuming is thaw: proc thaw 1234"],
        never: &["proc kill 1234"],
        ..BASE
    },
    Row {
        n: 266,
        args: &["kill", "-s", "CONT", "1234", "--dry-run"],
        says: &["resuming is thaw: proc thaw 1234"],
        never: &["proc kill 1234"],
        ..BASE
    },
    Row {
        n: 266,
        args: &["kill", "-CONT", "1234", "--dry-run"],
        says: &["resuming is thaw: proc thaw 1234"],
        never: &["proc kill 1234"],
        ..BASE
    },
    Row {
        n: 266, // TERM and 15: the text row 99 gives, with the user's own value
        args: &["kill", "-s", "TERM", "1234", "--dry-run"],
        says: &["proc kill always sends KILL; TERM is proc stop 1234 (or proc kill 1234 --graceful)"],
        never: &["--signal takes only KILL"],
        ..BASE
    },
    Row {
        n: 266,
        args: &["kill", "-s", "15", "1234", "--dry-run"],
        says: &["proc kill always sends KILL; 15 is proc stop 1234 (or proc kill 1234 --graceful)"],
        never: &["--signal takes only KILL"],
        ..BASE
    },
    Row {
        n: 209,
        args: &["pgrep", "-fl", "node"],
        says: &["node anywhere in the command line, like pgrep -f: proc by node --cmd"],
        ..BASE
    },
    Row {
        n: 215,
        args: &["lsof", "-nP", "-iTCP:3000", "-sTCP:LISTEN"],
        says: &["what is on port 3000: proc on :3000"],
        ..BASE
    },
    Row {
        n: 216,
        args: &["lsof", "-i", "tcp:3000"],
        says: &["what is on port 3000: proc on :3000"],
        ..BASE
    },
    Row {
        n: 218,
        args: &["lsof", "-nP", "-iTCP", "-sTCP:LISTEN"],
        says: &["the listening TCP ports with their process: proc ports"],
        ..BASE
    },
    Row {
        n: 219,
        args: &["lsof", "-c", "node"],
        says: &["node with its open files and ports: proc info node"],
        ..BASE
    },
    Row {
        n: 220,
        args: &["lsof", "+D", "."],
        says: &["what has a file open under a directory: proc for . --recursive"],
        ..BASE
    },
    Row {
        n: 221,
        args: &["lsof", "/etc/hosts"],
        says: &["what has a file open: proc for /etc/hosts"],
        ..BASE
    },
    Row {
        n: 221,
        args: &["lsof", "-t", "/etc/hosts"],
        says: &["what has a file open: proc for /etc/hosts (the PIDs are in its --json)"],
        ..BASE
    },
    Row {
        n: 222,
        args: &["fuser", "/etc/hosts", "--dry-run"],
        says: &["what has a file open: proc for /etc/hosts"],
        ..BASE
    },
    Row {
        n: 222,
        args: &["fuser", "-v", "/etc/hosts"],
        says: &["what has a file open: proc for /etc/hosts"],
        ..BASE
    },
    Row {
        n: 224,
        args: &["netstat", "-p", "tcp"],
        says: &["the listening TCP ports with their process: proc ports"],
        ..BASE
    },
    // The plain lines: an entry reads only the flags it knows, and any other
    // flag means no tip (R9)
    Row {
        n: 227,
        args: &["netstat", "-nr"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    Row {
        n: 227,
        args: &["netstat", "-rn"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    Row {
        n: 227,
        args: &["netstat", "-r"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    Row {
        n: 227,
        args: &["netstat", "-L"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    Row {
        n: 227,
        args: &["netstat", "-s"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    Row {
        n: 227,
        args: &["netstat", "-e"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    Row {
        n: 227, // bare: it lists connections, not listening ports
        args: &["netstat"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    Row {
        n: 266, // today's wrong tip (`proc kill 1234`) is gone
        args: &["kill", "-s", "HUP", "1234", "--dry-run"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    Row {
        n: 266,
        args: &["kill", "-s", "USR1", "1234", "--dry-run"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    // A second signal, or any flag a kill row does not read, leaves the line
    // without a tip: a HUP must not end in KILL, and a flag's value is no target
    Row {
        n: 266,
        args: &["kill", "-f", "-HUP", "1234", "--dry-run"],
        never: &["tip:", "Try:", "--cmd", "proc kill 1234"],
        ..BASE
    },
    Row {
        n: 266, // the other order
        args: &["kill", "-HUP", "-f", "1234", "--dry-run"],
        never: &["tip:", "Try:", "--cmd", "proc kill 1234"],
        ..BASE
    },
    Row {
        n: 266,
        args: &["kill", "--force", "-HUP", "1234", "--dry-run"],
        never: &["tip:", "Try:", "always forces", "proc kill 1234"],
        ..BASE
    },
    Row {
        n: 266,
        args: &["kill", "-KILL", "-s", "HUP", "1234", "--dry-run"],
        never: &["tip:", "Try:", "always sends KILL", "proc kill HUP", "proc kill 1234"],
        ..BASE
    },
    Row {
        n: 266,
        args: &["kill", "-STOP", "-u", "root", "1234", "--dry-run"],
        never: &["tip:", "Try:", "proc freeze"],
        ..BASE
    },
    Row {
        n: 266,
        args: &["kill", "-SIGCONT", "-u", "dev", "1234", "--dry-run"],
        never: &["tip:", "Try:", "proc thaw"],
        ..BASE
    },
    Row {
        n: 266, // -s reads its own value only: another flag is not read
        args: &["kill", "-s", "STOP", "-u", "root", "1234", "--dry-run"],
        never: &["tip:", "Try:", "proc freeze"],
        ..BASE
    },
    Row {
        n: 266, // proc's own flags are known
        args: &["kill", "-STOP", "1234", "--dry-run", "--yes"],
        says: &["pausing is freeze: proc freeze 1234 (proc thaw 1234 resumes)"],
        never: &["proc kill 1234"],
        ..BASE
    },
    Row {
        n: 92, // -SIGKILL is -KILL
        args: &["kill", "-SIGKILL", "node", "--dry-run"],
        says: &["proc kill always sends KILL: proc kill node"],
        ..BASE
    },
    Row {
        n: 92, // with a flag the row does not read
        args: &["kill", "-SIGKILL", "-f", "node", "--dry-run"],
        never: &["tip:", "Try:", "always sends KILL", "proc kill node"],
        ..BASE
    },
    Row {
        n: 265,
        args: &["killall", "-HUP", "nginx", "--dry-run"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    Row {
        n: 265,
        args: &["pkill", "-USR1", "node", "--dry-run"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    Row {
        n: 205, // proc has no user filter
        args: &["killall", "-u", "dev", "node", "--dry-run"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    Row {
        n: 205,
        args: &["pgrep", "-u", "dev", "node"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    Row {
        n: 205,
        args: &["lsof", "-u", "dev"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    Row {
        n: 222, // `-k` and `-m` with a file: no tip
        args: &["fuser", "-k", "/etc/hosts", "--dry-run"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    Row {
        n: 222, // two files: no tip
        args: &["fuser", "/etc/hosts", "/etc/passwd", "--dry-run"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    Row {
        n: 222,
        args: &["fuser", "-m", "/etc/hosts", "--dry-run"],
        never: &["tip:", "Try:"],
        ..BASE
    },
    // Pins: today's right text, kept
    Row {
        n: 251,
        args: &["netstat", "-ano"],
        says: &["the listening TCP ports with their process: proc ports"],
        ..BASE
    },
    Row {
        n: 51,
        args: &["netstat", "-tlnp"],
        says: &["the listening TCP ports with their process: proc ports"],
        ..BASE
    },
    Row {
        n: 52,
        args: &["netstat", "-an"],
        says: &["the listening TCP ports with their process: proc ports"],
        ..BASE
    },
    Row {
        n: 225,
        args: &["netstat", "-anv", "-p", "tcp"],
        says: &["the listening TCP ports with their process: proc ports"],
        ..BASE
    },
    Row {
        n: 53,
        args: &["ss", "-tlnp"],
        says: &["the listening TCP ports with their process: proc ports"],
        ..BASE
    },
    Row {
        n: 49,
        args: &["lsof", "-ti:3000"],
        says: &["what is on port 3000: proc on :3000 (the PIDs are in its --json)"],
        ..BASE
    },
    Row {
        n: 47,
        args: &["lsof", "-i", ":3000"],
        says: &["what is on port 3000: proc on :3000"],
        ..BASE
    },
    Row {
        n: 50,
        args: &["lsof", "-p", "1"],
        says: &["PID 1 with its open files and ports: proc info 1"],
        ..BASE
    },
    Row {
        n: 93,
        args: &["kill", "-s", "KILL", "node", "--dry-run"],
        says: &["--signal takes only KILL, and proc kill always sends KILL: proc kill node"],
        ..BASE
    },
    Row {
        n: 94,
        args: &["kill", "-s", "9", "node", "--dry-run"],
        says: &["--signal takes only KILL, and proc kill always sends KILL: proc kill node"],
        ..BASE
    },
    Row {
        n: 92,
        args: &["kill", "-KILL", "node", "--dry-run"],
        says: &["proc kill always sends KILL: proc kill node"],
        ..BASE
    },
    Row {
        n: 29,
        args: &["pkill", "-f", "node", "--dry-run"],
        says: &["node anywhere in the command line, like pkill -f: proc stop node --cmd (proc kill node --cmd sends KILL)"],
        ..BASE
    },
    Row {
        n: 27,
        args: &["killall", "node", "--dry-run"],
        says: &["every process named node, sent TERM like killall: proc stop node (proc kill node sends KILL)"],
        ..BASE
    },
    Row {
        n: 84,
        args: &["pgrep", "-f", "node"],
        says: &["node anywhere in the command line, like pgrep -f: proc by node --cmd"],
        ..BASE
    },
    Row {
        n: 83,
        args: &["pgrep", "node"],
        says: &["processes named node: proc by node; part of a name or command line, like pgrep: proc by node --cmd"],
        ..BASE
    },
    Row {
        n: 85,
        args: &["pgrep", "-l", "node"],
        says: &["processes named node: proc by node; part of a name or command line, like pgrep: proc by node --cmd"],
        ..BASE
    },
    Row {
        n: 154,
        args: &["top", "-o", "cpu"],
        says: &["sorted by CPU: proc watch --sort cpu"],
        ..BASE
    },
    // I. Windows habits (design 9.I, decided by R9). Only the switches on a
    // tool's tldr page, or in Microsoft's own examples for a PowerShell cmdlet,
    // get a tip. taskkill (tldr: /pid, /im, /f, /t)
    Row {
        n: 228,
        args: &["taskkill", "/PID", "1234", "/F"],
        says: &["taskkill /F is proc kill: proc kill 1234 (proc asks first; --yes skips the question)"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 228, // lowercase, as tldr writes it
        args: &["taskkill", "/pid", "1234", "/f"],
        says: &["taskkill /F is proc kill: proc kill 1234 (proc asks first; --yes skips the question)"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 228, // the verb ignores case too
        args: &["TASKKILL", "/PID", "1234", "/F"],
        says: &["taskkill /F is proc kill: proc kill 1234 (proc asks first; --yes skips the question)"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 228, // several targets are joined with a space, in the order typed
        args: &["taskkill", "/PID", "1234", "/IM", "node.exe", "/PID", "5678", "/F"],
        says: &["taskkill /F is proc kill: proc kill 1234 node.exe 5678 (proc asks first; --yes skips the question)"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 229,
        args: &["taskkill", "/PID", "1234"],
        says: &["without /F, taskkill asks the program to close, like proc stop: proc stop 1234 (proc kill 1234 forces)"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 230, // the user's own value stays, .exe included
        args: &["taskkill", "/IM", "node.exe", "/F"],
        says: &["taskkill /F is proc kill: proc kill node.exe (proc asks first; --yes skips the question)"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 231,
        args: &["taskkill", "/IM", "node.exe"],
        says: &["without /F, taskkill asks the program to close, like proc stop: proc stop node.exe (proc kill node.exe forces)"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 232,
        args: &["taskkill", "/IM", "node.exe", "/T"],
        says: &["proc stop node.exe stops node.exe only, not its children; to see them: proc tree node.exe"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 232,
        args: &["taskkill", "/PID", "1234", "/T"],
        says: &["proc stop 1234 stops PID 1234 only, not its children; to see them: proc tree 1234"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 232,
        args: &["taskkill", "/IM", "node.exe", "/T", "/F"],
        says: &["proc kill node.exe kills node.exe only, not its children; to see them: proc tree node.exe"],
        never: &["did you mean"],
        ..BASE
    },
    // taskkill: a switch or a value that is not on tldr's page, or that proc reads
    // as something else, gets no tip (R9, R1, R4)
    Row {
        n: 233,
        args: &["taskkill"],
        never: &["tip:", "Try:", "did you mean"],
        ..BASE
    },
    Row {
        n: 233,
        args: &["taskkill", "/F", "/FI", "IMAGENAME eq node.exe"],
        never: &["tip:", "Try:", "did you mean"],
        ..BASE
    },
    Row {
        n: 234,
        args: &["taskkill", "/FI", "PID ge 1000", "/IM", "*"],
        never: &["tip:", "Try:", "did you mean"],
        ..BASE
    },
    Row {
        n: 234,
        args: &["taskkill", "/IM", "*"],
        never: &["tip:", "Try:", "did you mean"],
        ..BASE
    },
    Row {
        n: 234,
        args: &["taskkill", "/IM", "node*"],
        never: &["tip:", "Try:", "did you mean"],
        ..BASE
    },
    Row {
        n: 234, // a number after /IM is a PID to proc, not a name
        args: &["taskkill", "/IM", "1234"],
        never: &["tip:", "Try:", "did you mean"],
        ..BASE
    },
    Row {
        n: 234,
        args: &["taskkill", "/PID", "node"],
        never: &["tip:", "Try:", "did you mean"],
        ..BASE
    },
    Row {
        n: 234, // a switch with no value
        args: &["taskkill", "/PID"],
        never: &["tip:", "Try:", "did you mean"],
        ..BASE
    },
    Row {
        n: 234,
        args: &["taskkill", "/S", "server", "/PID", "1234"],
        never: &["tip:", "Try:", "did you mean"],
        ..BASE
    },
    // tasklist (tldr: /fo)
    Row {
        n: 245,
        args: &["tasklist"],
        says: &["every process: proc list"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 250,
        args: &["tasklist", "/FO", "CSV"],
        says: &["every process as data: proc list --json (JSON, not CSV)"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 250, // as tldr writes it
        args: &["tasklist", "/fo", "csv"],
        says: &["every process as data: proc list --json (JSON, not CSV)"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 245,
        args: &["tasklist", "/FO", "TABLE"],
        says: &["every process: proc list"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 245,
        args: &["tasklist", "/fo", "list"],
        says: &["every process: proc list"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 246,
        args: &["tasklist", "/V"],
        never: &["tip:", "Try:", "did you mean"],
        ..BASE
    },
    Row {
        n: 247,
        args: &["tasklist", "/FI", "IMAGENAME eq node.exe"],
        never: &["tip:", "Try:", "did you mean"],
        ..BASE
    },
    Row {
        n: 249,
        args: &["tasklist", "/FI", "STATUS eq not responding"],
        never: &["tip:", "Try:", "did you mean"],
        ..BASE
    },
    Row {
        n: 250,
        args: &["tasklist", "/FO", "XML"],
        never: &["tip:", "Try:", "did you mean"],
        ..BASE
    },
    // Stop-Process (Microsoft examples 1-2; a bare value is -Id, position 0)
    Row {
        n: 243,
        args: &["Stop-Process", "-Name", "node", "-Force"],
        says: &["Stop-Process is KILL, like proc kill: proc kill node (proc asks first; --yes skips the question)"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 244,
        args: &["stop-process", "1234"],
        says: &["Stop-Process is KILL, like proc kill: proc kill 1234 (proc asks first; --yes skips the question)"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 244,
        args: &["Stop-Process", "-Id", "1234", "-Confirm", "-PassThru"],
        says: &["Stop-Process is KILL, like proc kill: proc kill 1234 (proc asks first; --yes skips the question)"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 244, // the parameters ignore case, the value is echoed as typed
        args: &["STOP-PROCESS", "-name", "Node.exe"],
        says: &["Stop-Process is KILL, like proc kill: proc kill Node.exe (proc asks first; --yes skips the question)"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 244, // a bare name: PowerShell's position 0 is -Id, so it is an error there too
        args: &["Stop-Process", "node"],
        never: &["tip:", "Try:", "did you mean"],
        ..BASE
    },
    Row {
        n: 244, // a comma list
        args: &["Stop-Process", "-Name", "node,python"],
        never: &["tip:", "Try:", "did you mean"],
        ..BASE
    },
    Row {
        n: 244, // a wildcard
        args: &["Stop-Process", "-Name", "node*"],
        never: &["tip:", "Try:", "did you mean"],
        ..BASE
    },
    Row {
        n: 244, // no target
        args: &["Stop-Process", "-Force"],
        never: &["tip:", "Try:", "did you mean"],
        ..BASE
    },
    Row {
        n: 244, // a parameter that is in no example
        args: &["Stop-Process", "-Id", "1234", "-WhatIf"],
        never: &["tip:", "Try:", "did you mean"],
        ..BASE
    },
    // Get-Process (Microsoft examples; a bare word is -Name, position 0)
    Row {
        n: 258,
        args: &["Get-Process"],
        says: &["every process: proc list"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 258, // the verb ignores case
        args: &["get-process"],
        says: &["every process: proc list"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 259,
        args: &["Get-Process", "-Name", "node"],
        says: &["processes named node: proc by node"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 259,
        args: &["Get-Process", "node"],
        says: &["processes named node: proc by node"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 259, // proc always shows the user
        args: &["Get-Process", "-Name", "node", "-IncludeUserName"],
        says: &["processes named node: proc by node"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 260,
        args: &["Get-Process", "-Id", "1234"],
        says: &["everything about PID 1234: proc info 1234"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 261,
        args: &["Get-Process", "-IncludeUserName"],
        says: &["every process, with its user: proc list"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 259,
        args: &["Get-Process", "-Name", "node*"],
        never: &["tip:", "Try:", "did you mean"],
        ..BASE
    },
    Row {
        n: 259,
        args: &["Get-Process", "-Module"],
        never: &["tip:", "Try:", "did you mean"],
        ..BASE
    },
    Row {
        n: 260, // a PID that is no number
        args: &["Get-Process", "-Id", "node"],
        never: &["tip:", "Try:", "did you mean"],
        ..BASE
    },
    // Get-NetTCPConnection is under the tool bar: no entry, and whatever it answers
    // today names no acting verb
    Row {
        n: 255,
        args: &["Get-NetTCPConnection", "-LocalPort", "3000"],
        never: &["proc kill", "proc stop", "proc free"],
        ..BASE
    },
    // PowerShell's aliases reaching proc's own verbs: kill is Stop-Process, ps is
    // Get-Process
    Row {
        n: 239,
        args: &["kill", "-Id", "1234"],
        says: &["a PID is a target, the number itself: proc kill 1234"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 240,
        args: &["kill", "-Name", "node", "-Force"],
        says: &["a name is a target: proc kill node; proc kill always forces"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 240,
        args: &["kill", "-Name", "node"],
        says: &["a name is a target: proc kill node"],
        never: &["did you mean", "always forces", "asks before"],
        ..BASE
    },
    Row {
        n: 240, // the parameter ignores case
        args: &["kill", "-name", "node"],
        says: &["a name is a target: proc kill node"],
        never: &["did you mean", "always forces", "asks before"],
        ..BASE
    },
    Row {
        n: 240,
        args: &["kill", "-NAME", "node.exe", "-force"],
        says: &["a name is a target: proc kill node.exe; proc kill always forces"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 241, // -WhatIf is in no Microsoft example
        args: &["kill", "-Name", "node", "-WhatIf"],
        never: &["tip:", "Try:", "did you mean"],
        ..BASE
    },
    Row {
        n: 242,
        args: &["kill", "-Name", "node", "-Confirm"],
        says: &["a name is a target: proc kill node; proc kill asks before it kills anything"],
        never: &["did you mean", "always forces"],
        ..BASE
    },
    Row {
        n: 242, // -Confirm wins when both are typed
        args: &["kill", "-Name", "node", "-Force", "-Confirm"],
        says: &["a name is a target: proc kill node; proc kill asks before it kills anything"],
        never: &["did you mean", "always forces"],
        ..BASE
    },
    Row {
        n: 242, // a wildcard is never every process
        args: &["kill", "-Name", "node*"],
        never: &["tip:", "Try:", "did you mean"],
        ..BASE
    },
    Row {
        n: 262,
        args: &["list", "-Name", "node"],
        says: &["a name is a target: proc list node"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 262, // ps reaches the same entry, and still says proc list
        args: &["ps", "-Name", "node"],
        says: &["a name is a target: proc list node"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 263,
        args: &["list", "-Id", "1234"],
        says: &["a PID is a target: proc info 1234"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 263,
        args: &["ps", "-Id", "1234"],
        says: &["a PID is a target: proc info 1234"],
        never: &["did you mean"],
        ..BASE
    },
    Row {
        n: 239, // a parameter that is in no brief example
        args: &["kill", "-Id", "1234", "-WhatIf"],
        never: &["tip:", "Try:", "did you mean"],
        ..BASE
    },
    Row {
        n: 263,
        args: &["list", "-Id", "1234", "-Module"],
        never: &["tip:", "Try:", "did you mean"],
        ..BASE
    },
    Row {
        n: 53, // a kept typo keeps its "did you mean" in any case
        args: &["Port"],
        says: &["did you mean 'ports'"],
        ..BASE
    },
    // The control: a .exe name is a name, with no hint
    Row {
        n: 238,
        args: &["kill", "nosuchproc-238.exe", "--dry-run"],
        never: &["taskkill", "/F", "tip:"],
        ..NOT_FOUND
    },
    // Pins: today's right text, kept
    Row {
        n: 252,
        args: &["ports", "-ano"],
        says: &["every port proc ports lists is a listening port: proc ports"],
        ..BASE
    },
];

/// A target that matches nothing, in a command that takes targets: exit 2,
/// `not_found`, and no `Usage:` block, which only a parse error has
const NOT_FOUND: Row = Row {
    exit: 2,
    reason: Some("not_found"),
    usage: false,
    ..BASE
};

/// A spelling that runs: exit 0, and a `note:` on stderr says what it did
const WORKS: Row = Row {
    exit: 0,
    reason: None,
    usage: false,
    ..BASE
};

/// proc itself refusing a value, not clap: exit 4, `invalid_input`, and no
/// `Usage:` block
const INVALID: Row = Row {
    usage: false,
    ..BASE
};

/// `proc free` refusing a target that is not a port: exit 4, `invalid_input`
const FREE: Row = Row {
    usage: false,
    ..BASE
};

/// The keys a failing document may carry (R5): a hint stays in the `error`
/// text. `info`'s document is its result and its error at once, so its counts
/// are here too
const ERROR_KEYS: [&str; 12] = [
    "action",
    "success",
    "error",
    "exit_code",
    "reason",
    "needs_confirmation",
    "processes",
    "not_found",
    "ruled_out_by",
    "found_count",
    "not_found_count",
    "count",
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
        Owned::spawn(&[]).expect("the listener prints PORT <n>")
    }

    /// A listener on `port`, or `None` when it can't bind it
    fn start_on(port: u32) -> Option<Self> {
        Owned::spawn(&["--port", &port.to_string()])
    }

    /// The listener with `args`, once it is up; `None` when it printed no port,
    /// as one that can't bind the port it was given does before it ends
    fn spawn(args: &[&str]) -> Option<Self> {
        let dir = tempfile::tempdir().unwrap();
        let mut child = std::process::Command::new(built::example("listener"))
            .args(args)
            .current_dir(dir.path())
            .stdout(Stdio::piped())
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn the listener example");
        // the listener prints `PORT <n>` once it is up
        let mut line = String::new();
        BufReader::new(child.stdout.take().unwrap())
            .read_line(&mut line)
            .unwrap();
        let port = line
            .strip_prefix("PORT ")
            .and_then(|port| port.trim().parse().ok())
            .unwrap_or(0);
        let owned = Owned { child, port, dir };
        (port != 0).then_some(owned)
    }

    /// [`Owned::start`], again until no process has the listener's port as
    /// its PID: a row about a number that is a port and no PID needs that
    fn start_with_no_pid_as_its_port() -> Self {
        (0..50)
            .map(|_| Owned::start())
            .find(|owned| is_no_pid(owned.port))
            .expect("a listener whose port is no PID")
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

/// The exit code of `proc <args> --json`
fn exit_of(args: [String; 2]) -> Option<i32> {
    proc_cmd()
        .args(args)
        .arg("--json")
        .output()
        .unwrap()
        .status
        .code()
}

/// Whether proc finds no process with this PID (`info` exits 2, not found)
fn is_no_pid(n: u16) -> bool {
    exit_of(["info".to_string(), n.to_string()]) == Some(2)
}

/// Whether proc finds no process with this PID and nothing listening on this
/// port: both lookups exit 2 (not found)
fn is_gone(n: u16) -> bool {
    exit_of(["on".to_string(), format!(":{n}")]) == Some(2) && is_no_pid(n)
}

/// A number from `from` up to 65535 that is no live PID and has nothing
/// listening, found by asking proc
fn gone_from(from: u16) -> u16 {
    (from..=65_535)
        .find(|n| is_gone(*n))
        .expect("a number that is no PID and no listening port")
}

/// The placeholders a row's text holds, filled in
struct Fill {
    owned: Option<Owned>,
    /// `{gone}` and `{gone2}`
    gone: Option<(u16, u16)>,
}

impl Fill {
    fn for_row(row: &Row) -> Self {
        let text: Vec<&str> = row.args.iter().chain(row.says).copied().collect();
        let has = |p: &str| text.iter().any(|t| t.contains(p));
        let owned = ["{pid}", "{port}", "{name}", "{dir}"]
            .iter()
            .any(|p| has(p))
            .then(Owned::start_with_no_pid_as_its_port);
        let gone = (has("{gone}") || has("{gone2}")).then(|| {
            let first = gone_from(60_000);
            (first, gone_from(first + 1))
        });
        Fill { owned, gone }
    }

    fn text(&self, text: &str) -> String {
        let mut text = text.to_string();
        if let Some(owned) = &self.owned {
            text = text
                .replace("{pid}", &owned.child.id().to_string())
                .replace("{port}", &owned.port.to_string())
                .replace(
                    "{name}",
                    &format!("listener{}", std::env::consts::EXE_SUFFIX),
                )
                .replace("{dir}", &owned.dir.path().to_string_lossy());
        }
        if let Some((first, second)) = self.gone {
            text = text
                .replace("{gone2}", &second.to_string())
                .replace("{gone}", &first.to_string());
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
    let shown = format!("row {}: proc {}", row.n, args.join(" "));
    let exit = match row.windows_exit {
        Some(windows) if cfg!(windows) => windows,
        _ => row.exit,
    };
    // where the command is not supported (freeze and thaw on Windows) the exit
    // code is all the row says: its words are those of the other systems
    let unsupported = exit != row.exit;
    let says: Vec<String> = row
        .says
        .iter()
        .filter(|_| !unsupported)
        .map(|text| fill.text(text))
        .collect();
    let never: &[&str] = if unsupported { &[] } else { row.never };
    let reason = row.reason.filter(|_| !unsupported);

    // human: the tip in stderr, under the command's own Usage line
    let out = proc_cmd().args(&args).output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(exit), "{shown}: {stderr}");
    if row.usage {
        check_usage(row, &stderr);
    } else {
        assert!(!stderr.contains("Usage:"), "{shown}: {stderr}");
    }
    for fragment in &says {
        assert!(
            stderr.contains(fragment),
            "{shown} says {fragment:?}: {stderr}"
        );
    }
    for fragment in never {
        assert!(
            !stderr.contains(fragment),
            "{shown} must not say {fragment:?}: {stderr}"
        );
    }
    // where the command is not supported there is no note either
    for fragment in row.note.iter().filter(|_| !unsupported) {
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
    if let Some(reason) = reason {
        assert_eq!(json["reason"], reason, "{shown}: {json}");
    }
    let error = json["error"].as_str().unwrap_or_default();
    for fragment in &says {
        assert!(
            error.contains(fragment),
            "{shown} says {fragment:?}: {json}"
        );
    }
    for fragment in never {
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
    // a flag is typed as it is, or with its value after an `=`
    let spells = |word: &str| {
        row.args
            .iter()
            .any(|arg| *arg == word || arg.starts_with(&format!("{word}=")))
    };
    // the command a row was typed after, by its own name (`top` is `watch`)
    let command = Cli::command()
        .find_subcommand(first)
        .map(|command| command.get_name().to_string());
    let after = |cmd: &str| command.as_deref() == Some(cmd);
    match typed {
        // a verb is matched ignoring ASCII case (`Stop-Process`, `stop-process`)
        Typed::Verb(verb) => first.eq_ignore_ascii_case(verb),
        Typed::Flag { cmd, flag } => after(cmd) && spells(flag),
        Typed::Value { cmd, flag, value } => {
            let joined = format!("{flag}={value}");
            let apart = row
                .args
                .windows(2)
                .any(|pair| pair[0] == *flag && pair[1] == *value);
            after(cmd) && (apart || row.args.contains(&joined.as_str()))
        }
        Typed::Extra { cmd, shape } => {
            first == *cmd && row.args[1..].iter().any(|arg| shape_of(arg) == *shape)
        }
        Typed::NoTarget { alias } => row.args == [*alias],
        Typed::Bare(shape) => {
            // a number the row picks at run time is a number
            let typed = if matches!(first, "{gone}" | "{gone2}" | "{port}" | "{pid}") {
                Shape::Number
            } else {
                shape_of(first)
            };
            Cli::command().find_subcommand(first).is_none()
                && row.args.len() == 1
                && typed == *shape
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

/// A row of a name that works (`ps aux`): proc answers as it always did (exit 0,
/// nothing listed, the name in `not_found`), says on stderr what it read the
/// word as, and says nothing of it in the JSON. The rows are in the table, so a
/// new one is tried here without a line of its own
#[test]
fn every_name_row_works_and_says_what_ran() {
    let mut tried = 0;
    for guess in GUESSES {
        let Typed::Name(name) = guess.typed else {
            continue;
        };
        tried += 1;
        assert_eq!(guess.from, format!("ps {name}"));
        let note = format!(
            "note: '{name}' is read as a name; proc ps already lists every process, like ps {name}"
        );
        let out = proc_cmd().args(["ps", name]).output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(0), "ps {name}: {stderr}");
        assert_eq!(stderr.trim_end(), note, "ps {name}");
        assert!(
            String::from_utf8_lossy(&out.stdout).contains(&format!("No processes named '{name}'")),
            "ps {name}"
        );

        let out = proc_cmd().args(["ps", name, "--json"]).output().unwrap();
        assert_eq!(out.status.code(), Some(0), "ps {name} --json");
        assert!(out.stderr.is_empty(), "ps {name} --json");
        let json: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(json["not_found"], serde_json::json!([name]), "{json}");
        assert!(!json.to_string().contains("read as"), "{json}");
    }
    assert_eq!(tried, 5, "aux, ax, axu, auxf, auxww");
}

/// Whether a flag is spelled as a PowerShell parameter (`-Id`, `-Name`): the
/// table matches those ignoring ASCII case, as `flag_row` does
fn powershell_style(flag: &str) -> bool {
    let mut letters = flag.strip_prefix('-').unwrap_or_default().chars();
    letters.next().is_some_and(|c| c.is_ascii_uppercase())
        && letters.next().is_some_and(|c| c.is_ascii_lowercase())
}

/// The flags a command takes as proc's own, long and short, as they are typed
fn flags_of(command: &clap::Command) -> Vec<String> {
    let mut flags = Vec::new();
    for arg in command.get_arguments() {
        if let Some(long) = arg.get_long() {
            flags.push(format!("--{long}"));
        }
        if let Some(short) = arg.get_short() {
            flags.push(format!("-{short}"));
        }
    }
    flags
}

/// Flags a command takes that the table also reads, each a decision: the
/// command takes the flag with its own meaning, and the row only changes what
/// proc says when the line is wrong (`on -i :3000` is `lsof -i :3000`)
const TAKEN_AND_READ: &[(&str, &str)] = &[("on", "-i"), ("ports", "-n")];

/// When someone adds `find`, `who` or `htop` as a command, an alias, or a flag
/// of the command a row is typed after, the test fails until the row moves to
/// its new answer. A verb is compared ignoring ASCII case, as `verb_tip` reads
/// it; a flag exactly, except a PowerShell parameter (`-Name`, `-Id`), as
/// `flag_row` reads it. `Value` entries (`list --sort rss`) are not covered: a
/// value that becomes valid does not fail this test
#[test]
fn a_new_name_does_not_take_a_guessed_spelling() {
    let cli = Cli::command();
    let mut taken: Vec<String> = Vec::new();
    let mut undecided: Vec<String> = Vec::new();
    for command in cli.get_subcommands() {
        taken.push(command.get_name().to_string());
        taken.extend(command.get_all_aliases().map(str::to_string));
    }
    for guess in GUESSES {
        match guess.typed {
            Typed::Verb(verb) => {
                assert!(
                    !taken.iter().any(|name| name.eq_ignore_ascii_case(verb)),
                    "{verb} is a command or an alias now: move its row to its new answer"
                );
            }
            Typed::Flag { cmd, flag } if guess.answer == Answer::Teaches => {
                let command = cli
                    .find_subcommand(cmd)
                    .unwrap_or_else(|| panic!("{cmd} is no command"));
                let takes = flags_of(command).into_iter().any(|own| {
                    own == flag || (powershell_style(flag) && own.eq_ignore_ascii_case(flag))
                });
                if takes != TAKEN_AND_READ.contains(&(cmd, flag)) {
                    undecided.push(format!("{cmd} {flag}"));
                }
            }
            _ => {}
        }
    }
    assert!(
        undecided.is_empty(),
        "a flag a command takes needs a decision in TAKEN_AND_READ (and its row moves to its new \
         answer); a flag it no longer takes leaves the list: {undecided:?}"
    );
}

/// The letters other tools give their short flags (`lsof -p`, `ps -e`, `kill
/// -9`): a proc short flag on one of them reads as that tool's flag
const BORROWED_LETTERS: &[char] = &['p', 'l', 'n', 's', 'f', 't', 'k', 'u', 'a', 'e', 'A', '9'];

/// The short flags proc has today on a borrowed letter, with their long names:
/// each is a decision recorded here, with its meaning. A new short flag on a
/// borrowed letter needs one too
const GRANDFATHERED_LETTERS: &[(&str, char, &str)] = &[
    ("list", 'p', "path"),
    ("ports", 'l', "local"),
    ("ports", 'e', "exposed"),
    ("watch", 'l', "limit"),
    ("stop", 't', "timeout"),
    ("unstick", 't', "timeout"),
    ("stuck", 't', "timeout"),
    ("wait", 't', "timeout"),
    ("orphans", 'k', "kill"),
    ("stuck", 'k', "kill"),
    ("unstick", 'f', "force"),
    ("tree", 'a', "ancestors"),
    // `-9` has no long name: it is `kill -9`, hidden, and proc's own KILL
    ("kill", '9', ""),
    // `-n` is a count in five commands and seconds in two (ROADMAP: "Spellings
    // that mean one thing")
    ("by", 'n', "limit"),
    ("in", 'n', "limit"),
    ("for", 'n', "limit"),
    ("list", 'n', "limit"),
    ("ports", 'n', "limit"),
    ("watch", 'n', "interval"),
    ("wait", 'n', "interval"),
];

/// A new short flag never takes a letter another tool gave a meaning without a
/// recorded decision, so a habit typed after the right command does not do
/// something else. Every `-s` is `--sort`
#[test]
fn a_new_short_flag_does_not_take_a_borrowed_letter() {
    let cli = Cli::command();
    let mut undecided: Vec<String> = Vec::new();
    for command in cli.get_subcommands() {
        for arg in command.get_arguments() {
            let Some(short) = arg.get_short() else {
                continue;
            };
            if !BORROWED_LETTERS.contains(&short) {
                continue;
            }
            let long = arg.get_long().unwrap_or_default();
            let recorded = match short {
                's' => long == "sort",
                _ => GRANDFATHERED_LETTERS.contains(&(command.get_name(), short, long)),
            };
            if !recorded {
                undecided.push(format!("{} -{short}/--{long}", command.get_name()));
            }
        }
    }
    assert!(
        undecided.is_empty(),
        "a borrowed letter needs a recorded decision in GRANDFATHERED_LETTERS: {undecided:?}"
    );
}

/// R5: a tip is text in `error`. No document a guess prints has a key a script
/// could act on, at any depth
#[test]
fn hints_are_never_json_keys() {
    for row in ROWS {
        let fill = Fill::for_row(row);
        let args: Vec<String> = row.args.iter().map(|arg| fill.text(arg)).collect();
        let out = proc_cmd().args(&args).arg("--json").output().unwrap();
        let json: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
            panic!(
                "row {}: proc {} --json: not one JSON document: {e}",
                row.n,
                args.join(" ")
            )
        });
        let mut found = Vec::new();
        keys(&json, &mut found);
        for key in &found {
            assert!(
                !HINT_KEYS.contains(&key.as_str()),
                "row {}: proc {} --json has the key {key}",
                row.n,
                args.join(" ")
            );
        }
    }
}

/// How a row is typed, as the CONTRIBUTING table shows it
fn typed_as(typed: &Typed) -> String {
    let sample = |shape: &Shape| match shape {
        Shape::Port => ":3000",
        Shape::Number => "3000",
        Shape::BigNumber => "70000",
        Shape::PortForm => "3000/tcp",
        Shape::PortRange => "3000-3005",
        Shape::Name => "node",
    };
    match typed {
        Typed::Verb(verb) => format!("proc {verb}"),
        Typed::Flag { cmd, flag } => format!("proc {cmd} {flag}"),
        Typed::Value { cmd, flag, value } => format!("proc {cmd} {flag} {value}"),
        Typed::Extra { cmd, shape } => format!("proc {cmd} {}", sample(shape)),
        Typed::NoTarget { alias } => format!("proc {alias}"),
        Typed::Bare(shape) | Typed::Target(shape) => format!("proc {}", sample(shape)),
        Typed::Name(name) => format!("proc ps {name}"),
    }
}

/// The first word of the table's answer column
fn answer_word(answer: Answer) -> &'static str {
    match answer {
        Answer::Teaches => "tip",
        Answer::Works => "works",
        Answer::Plain => "plain",
    }
}

/// The lines of CONTRIBUTING's guess table, each as its cells
fn contributing_table() -> Vec<Vec<String>> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/CONTRIBUTING.md"))
        .expect("CONTRIBUTING.md");
    let section = text
        .split("\n## ")
        .find(|section| section.starts_with("Guesses: habits from other tools"))
        .expect("CONTRIBUTING.md has the section 'Guesses: habits from other tools'");
    section
        .lines()
        .filter(|line| line.starts_with("| `proc "))
        .map(|line| {
            // a pipe inside a cell is written `\|`, as Markdown needs
            line.replace("\\|", "\u{1}")
                .trim_matches('|')
                .split('|')
                .map(|cell| cell.trim().replace('\u{1}', "|"))
                .collect()
        })
        .collect()
}

/// The table in CONTRIBUTING.md is the convention (R8): every entry of
/// `GUESSES` is a line of it, with what is typed, the tool it comes from, and
/// the answer's kind (`tip`, `works`, `plain`), and no line is left for an
/// entry that is gone
#[test]
fn every_row_is_in_contributing() {
    let table = contributing_table();
    for guess in GUESSES {
        let typed = format!("`{}`", typed_as(&guess.typed));
        let from = format!("`{}`", guess.from);
        let word = answer_word(guess.answer);
        assert!(
            table.iter().any(|cells| cells.len() == 3
                && cells[0] == typed
                && cells[1] == from
                && cells[2].starts_with(&format!("{word}: "))),
            "CONTRIBUTING.md's table has no line `| {typed} | {from} | {word}: ... |`"
        );
    }
    assert_eq!(
        table.len(),
        GUESSES.len(),
        "a line of CONTRIBUTING.md's table is left for an entry that is gone"
    );
}

/// What `proc <args>` printed on stdout
fn stdout_of(args: &[&str]) -> String {
    let out = proc_cmd().args(args).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "proc {args:?}");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// A spelling that works is hidden: `kill --help` and the completions of `kill`
/// (the words of bash, the lines of fish) have neither `--signal` nor `-9`,
/// which `stop --signal` keeps in its own
#[test]
fn every_help_hides_working_spellings() {
    let help = stdout_of(&["kill", "--help"]);
    assert!(!help.contains("--signal"), "{help}");
    assert!(!help.contains("-9"), "{help}");

    // bash: the options of the kill command, and of no other
    let bash = stdout_of(&["completions", "bash"]);
    let after = bash
        .split("        proc__subcmd__kill)\n            opts=\"")
        .nth(1)
        .expect("the options of kill in the bash completions");
    let opts = after.split('"').next().expect("the closing quote");
    assert!(opts.split(' ').any(|opt| opt == "--graceful"), "{opts}");
    assert!(!opts.contains("--signal"), "{opts}");
    assert!(!opts.split(' ').any(|opt| opt == "-9"), "{opts}");

    // fish: one line per flag
    let fish = stdout_of(&["completions", "fish"]);
    let kill_lines: Vec<&str> = fish
        .lines()
        .filter(|line| line.contains("__fish_proc_using_subcommand kill\""))
        .collect();
    assert!(kill_lines.iter().any(|line| line.contains("-l graceful")));
    assert!(kill_lines.iter().all(|line| !line.contains("-l signal")));
    assert!(kill_lines.iter().all(|line| !line.contains("-s 9")));
    // stop keeps its own, which is documented
    assert!(fish.contains("__fish_proc_using_subcommand stop\" -s S -l signal"));

    // every shell, and the man page: the words that describe the two hidden
    // arguments are nowhere, though the words of the visible ones are
    for shell in ["bash", "zsh", "fish", "elvish", "powershell"] {
        let script = stdout_of(&["completions", shell]);
        assert!(script.contains("graceful"), "{shell}");
        assert!(!script.contains("as other tools spell it"), "{shell}");
    }
    let man = stdout_of(&["manpage"]);
    assert!(man.contains("graceful"));
    assert!(!man.contains("as other tools spell it"));
}

/// A signal other than KILL and TERM is refused with the one fact that
/// `proc kill` sends KILL, and with no command that ends in KILL: `proc stop -S`
/// kills what outlives its timeout, and a HUP or a pause never ends. STOP and
/// CONT are the signal table's `freeze` and `thaw`, as `kill -s` says
#[test]
fn another_signal_names_no_command_that_ends_in_kill() {
    let said = |signal: &str| {
        let out = proc_cmd()
            .args(["kill", "--signal", signal, "node", "--dry-run"])
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        assert_eq!(out.status.code(), Some(4), "{signal}: {stderr}");
        stderr
    };
    for signal in ["HUP", "2", "INT", "USR1", "sighup", "1"] {
        let stderr = said(signal);
        assert!(
            stderr.contains("Invalid input: proc kill always sends KILL"),
            "{stderr}"
        );
        for never in ["proc stop", "-S", "freeze", "thaw", "another signal"] {
            assert!(!stderr.contains(never), "{signal}: {stderr}");
        }
    }
    assert!(said("STOP").contains(
        "proc kill always sends KILL; pausing is freeze: proc freeze node (proc thaw node resumes)"
    ));
    assert!(said("CONT").contains("proc kill always sends KILL; resuming is thaw: proc thaw node"));
}

/// `stop --signal` refuses the numbers it does not take, with the name to write; the refusal is the same with and without `--dry-run`, and
/// says no note first
#[cfg(unix)]
#[test]
fn stop_refuses_the_other_numbers_and_names_the_word_to_write() {
    let owned = Owned::start();
    let pid = owned.child.id().to_string();
    for (number, said) in [
        (
            "10",
            "proc takes only the signal numbers 1, 2, 3, 6, 9 and 15; write the name: --signal USR1",
        ),
        (
            "09",
            "proc takes only the signal numbers 1, 2, 3, 6, 9 and 15; write the name: --signal USR1",
        ),
        (
            "0",
            "0 is not a signal number; write the name: --signal USR1",
        ),
        (
            "99999",
            "99999 is not a signal number; write the name: --signal USR1",
        ),
    ] {
        for extra in ["--dry-run", "--yes"] {
            let out = proc_cmd()
                .args(["stop", &pid, "--signal", number, extra])
                .output()
                .unwrap();
            let stderr = String::from_utf8_lossy(&out.stderr);
            assert_eq!(out.status.code(), Some(4), "{number} {extra}: {stderr}");
            assert!(stderr.contains(said), "{number} {extra}: {stderr}");
            assert!(!stderr.contains("note:"), "{number} {extra}: {stderr}");
        }
    }
}

/// The note of a number stop took comes before the error of a target that
/// matched nothing
#[cfg(unix)]
#[test]
fn the_note_of_a_signal_number_comes_before_the_error() {
    let fill = Fill::for_row(&Row {
        args: &["{gone}"],
        ..BASE
    });
    let gone = fill.text("{gone}");
    let out = proc_cmd()
        .args(["stop", &gone, "--signal", "9", "--dry-run"])
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{stderr}");
    let note = stderr.find("note: signal 9 is KILL; proc writes it --signal KILL");
    let error = stderr.find("No process found");
    assert!(note.is_some() && error.is_some(), "{stderr}");
    assert!(note < error, "{stderr}");
}

/// A signal number reaches the process as its own signal: `--signal 2` is INT,
/// `--signal 1` is HUP, and the note is human output only
#[cfg(unix)]
#[test]
fn stop_sends_the_signal_a_number_names() {
    use std::os::unix::process::ExitStatusExt;
    for (number, signal) in [("2", 2), ("1", 1)] {
        let mut owned = Owned::start();
        let pid = owned.child.id().to_string();
        let out = proc_cmd()
            // the listener ends on the signal at once: it sets INT and HUP back to
            // their defaults, which a test started as a background job inherits
            // ignored (then stop's KILL after the timeout was what ended it)
            .args(["stop", &pid, "--signal", number, "--yes"])
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(0), "{number}: {stderr}");
        assert!(stderr.contains("note: signal"), "{number}: {stderr}");
        let status = owned.child.wait().unwrap();
        assert_eq!(status.signal(), Some(signal), "{number}: {status:?}");
    }
}

/// The note is said before the lookup, so before the error of a target that
/// matched nothing
#[test]
fn the_note_of_a_working_spelling_comes_before_the_error() {
    let fill = Fill::for_row(&Row {
        args: &["{gone}"],
        ..BASE
    });
    let gone = fill.text("{gone}");
    let out = proc_cmd()
        .args(["kill", "-9", &gone, "--dry-run"])
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{stderr}");
    let note = stderr.find("note: proc kill always sends KILL (signal 9)");
    let error = stderr.find("No process found");
    assert!(note.is_some() && error.is_some(), "{stderr}");
    assert!(note < error, "{stderr}");
}

/// The cluster is read as clap reads any: `-yj -9` has `-j`, so it is JSON and
/// says nothing on stderr; `-9` after `--` is a target, a name no process has
#[test]
fn nine_is_a_flag_in_a_cluster_and_a_name_after_the_dashes() {
    let owned = Owned::start();
    let pid = owned.child.id().to_string();
    let out = proc_cmd()
        .args(["kill", "-yj", "-9", &pid, "--dry-run"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    let json: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["success"], true, "{json}");

    let out = proc_cmd()
        .args(["kill", "--dry-run", "--", "-9"])
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{stderr}");
    assert!(!stderr.contains("KILL"), "{stderr}");
    assert!(!stderr.contains("note:"), "{stderr}");
}

/// `--start-time -9` is a refused value, as it was: the digit is the value of
/// the flag, not the short flag `-9`
#[test]
fn a_negative_start_time_is_still_refused() {
    let owned = Owned::start();
    let pid = owned.child.id().to_string();
    let out = proc_cmd()
        .args(["kill", &pid, "--start-time", "-9", "--dry-run"])
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(4), "{stderr}");
    assert!(
        stderr.contains("invalid value '-9' for '--start-time <SECONDS>': can't be negative"),
        "{stderr}"
    );
    assert!(!stderr.contains("note:"), "{stderr}");
}

/// `-9` and `--signal KILL` change nothing about what `--yes` does: they kill
/// the one listener the line names and no other, and the receipt has the
/// keys of the same line without them
#[test]
fn the_working_spellings_send_what_kill_always_sends() {
    let mut keys_of_a_kill = Vec::new();
    for extra in [&[][..], &["-9"], &["--signal", "KILL"]] {
        let mut victim = Owned::start();
        let mut bystander = Owned::start();
        let pid = victim.child.id().to_string();
        let out = proc_cmd()
            .args(["kill", &pid])
            .args(extra)
            .args(["--yes", "--json"])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0), "{extra:?}: {out:?}");
        assert!(out.stderr.is_empty(), "{extra:?}: {out:?}");
        let json: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(json["success"], true, "{extra:?}: {json}");
        assert_eq!(
            json["processes"].as_array().map(Vec::len),
            Some(1),
            "{json}"
        );
        assert_eq!(json["processes"][0]["pid"], victim.child.id(), "{json}");
        let status = victim.child.wait().unwrap();
        #[cfg(unix)]
        assert_eq!(
            std::os::unix::process::ExitStatusExt::signal(&status),
            Some(9)
        );
        #[cfg(not(unix))]
        assert!(!status.success());
        assert!(bystander.child.try_wait().unwrap().is_none(), "{extra:?}");
        let mut found = Vec::new();
        keys(&json, &mut found);
        found.sort();
        keys_of_a_kill.push(found);
    }
    assert_eq!(keys_of_a_kill[0], keys_of_a_kill[1]);
    assert_eq!(keys_of_a_kill[0], keys_of_a_kill[2]);
}

/// A spelling that runs is no tip: a line that has one and fails for another
/// reason gets the error of that reason, not the note of the spelling
#[test]
fn a_working_spelling_is_never_the_tip_of_another_error() {
    for args in [
        &["kill", "-9", "node", "--bogus"][..],
        &["kill", "--signal", "KILL", "node", "--bogus"],
        &["kill", "--signal=KILL", "node", "--name"],
    ] {
        let out = proc_cmd().args(args).output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(4), "{args:?}: {stderr}");
        assert!(!stderr.contains("changes nothing"), "{args:?}: {stderr}");
        assert!(!stderr.contains("note:"), "{args:?}: {stderr}");
    }
}

/// Row 179: a first argument that is a port reads as the port lookup. It is
/// the same line as `proc on :<port>`: the same output, the same exit code,
/// and no note, because nothing was guessed that the output does not already say
#[test]
fn a_leading_port_is_the_port_lookup() {
    let owned = Owned::start();
    let port = format!(":{}", owned.port);
    let direct = proc_cmd().args(["on", &port]).output().unwrap();
    let typed = proc_cmd().arg(&port).output().unwrap();
    let stdout = String::from_utf8_lossy(&typed.stdout);
    let stderr = String::from_utf8_lossy(&typed.stderr);
    assert_eq!(typed.status.code(), Some(0), "{stderr}");
    assert!(
        stdout.contains(&format!("Port {} is used by", owned.port)),
        "{stdout}"
    );
    assert!(!stderr.contains("note:"), "{stderr}");
    // the card is the same but for its uptime and its resource use, which both change between two runs
    let card = |out: &[u8]| {
        String::from_utf8_lossy(out)
            .lines()
            .filter(|line| !line.contains("Started:") && !line.contains("Resources:"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    assert_eq!(card(&typed.stdout), card(&direct.stdout));
}

/// With nothing listening it fails as `on` does: exit 2, not found
#[test]
fn a_leading_port_nothing_listens_on_is_not_found() {
    let fill = Fill::for_row(&Row {
        args: &["{gone}"],
        ..BASE
    });
    let gone = fill.text("{gone}");
    let out = proc_cmd().arg(format!(":{gone}")).output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{stderr}");
    assert!(
        stderr.contains(&format!("No process listening on port {gone}")),
        "{stderr}"
    );
}

/// Several ports: every one is a target of `on`
#[test]
fn leading_ports_are_all_targets_of_on() {
    let first = Owned::start();
    let second = Owned::start();
    let out = proc_cmd()
        .args([format!(":{}", first.port), format!(":{}", second.port)])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{stdout}");
    for owned in [&first, &second] {
        assert!(
            stdout.contains(&format!("Port {} is used by", owned.port)),
            "{stdout}"
        );
    }
}

/// `--json` reports the command that ran: `on`
#[test]
fn a_leading_port_with_json_reports_on() {
    let owned = Owned::start();
    let out = proc_cmd()
        .args([format!(":{}", owned.port), "--json".to_string()])
        .output()
        .unwrap();
    let json: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(out.status.code(), Some(0), "{json}");
    assert_eq!(json["action"], "on", "{json}");
}

/// `proc :3000 --help` is the help of `on`, with either spelling of the flag:
/// the port is rewritten to the command, and the help is not a lookup
#[test]
fn a_leading_port_with_help_is_the_help_of_on() {
    for flag in ["--help", "-h"] {
        let out = proc_cmd().args([":3000", flag]).output().unwrap();
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(0), "{flag}: {stderr}");
        // the usage line names the program's file: `proc.exe` on Windows
        let usage = format!("Usage: proc{} on", std::env::consts::EXE_SUFFIX);
        assert!(stdout.contains(&usage), "{flag}: {stdout}");
        assert!(!stderr.contains("note:"), "{flag}: {stderr}");
    }
}

/// A control character in a typed word never reaches a tip raw: the tip
/// writes it as `\x1b`, so a name from a script cannot move the cursor or
/// recolour the terminal. Every tip that echoes a word goes through one place
#[test]
fn a_control_character_in_a_typed_word_is_escaped_in_the_tip() {
    let word = "a\u{1b}[31mb";
    for line in [
        vec!["pgrep", word],
        vec!["pkill", word, "--dry-run"],
        vec!["killall", word, "--dry-run"],
        vec!["grep", word],
        vec!["find", word],
        vec!["show", word],
        vec!["pause", word],
        vec!["procs", word],
        vec!["kill", "-f", word, "--dry-run"],
    ] {
        let out = proc_cmd().args(&line).output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(!stderr.contains('\u{1b}'), "{line:?}: {stderr:?}");
        assert!(stderr.contains("a\\x1b[31mb"), "{line:?}: {stderr:?}");
        // and under --json the document still parses, with the same escape
        let mut json_line = line.clone();
        json_line.push("--json");
        let out = proc_cmd().args(&json_line).output().unwrap();
        let json: Value = serde_json::from_slice(&out.stdout).unwrap();
        let said = json["error"].as_str().expect("an error text");
        assert!(!said.contains('\u{1b}'), "{json_line:?}: {said:?}");
    }
}

/// The rewrite never runs a value validation refuses: `:99999` is clap's
/// unrecognized subcommand, exit 4
#[test]
fn a_leading_value_that_is_no_port_is_not_rewritten() {
    for line in [&[":99999"][..], &[":0"], &[":abc"]] {
        let out = proc_cmd().args(line).output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(4), "{line:?}: {stderr}");
        assert!(
            stderr.contains("unrecognized subcommand"),
            "{line:?}: {stderr}"
        );
    }
}

/// Only a first argument is read: after a flag, or after a verb, `:port` is a
/// target like any other, and a verb after the port is a name of `on`
#[test]
fn only_the_first_argument_is_read_as_a_port() {
    let flag_first = proc_cmd().args(["--json", ":3000"]).output().unwrap();
    assert_eq!(flag_first.status.code(), Some(4));
    let json: Value = serde_json::from_slice(&flag_first.stdout).unwrap();
    assert_eq!(json["action"], ":3000", "{json}");

    let fill = Fill::for_row(&Row {
        args: &["{gone}"],
        ..BASE
    });
    let gone = fill.text("{gone}");
    let out = proc_cmd()
        .args([format!(":{gone}"), "kill".to_string()])
        .output()
        .unwrap();
    // `on` says what it did not find on stdout
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(2), "{stdout}");
    assert!(
        stdout.contains("No process found matching 'kill'"),
        "{stdout}"
    );
}

/// A change command keeps its own line
#[test]
fn a_verb_first_is_left_as_typed() {
    let fill = Fill::for_row(&Row {
        args: &["{gone}"],
        ..BASE
    });
    let gone = fill.text("{gone}");
    let out = proc_cmd()
        .args([
            "kill".to_string(),
            format!(":{gone}"),
            "--dry-run".to_string(),
        ])
        .output()
        .unwrap();
    let json_action = proc_cmd()
        .args(["kill".to_string(), format!(":{gone}"), "--json".to_string()])
        .output()
        .unwrap();
    let json: Value = serde_json::from_slice(&json_action.stdout).unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(json["action"], "kill", "{json}");
}

/// A live process the test did not start whose PID is a port number (see
/// `stand_in`), and `b`, a listener the test owns on that port: the number is
/// then both a live PID and a port another process holds. The tests only read
/// about the process or preview a command on it, so nothing acts on it
struct Both {
    pid: u32,
    name: String,
    b: Owned,
}

impl Both {
    /// `candidate` as the stand-in, with the listener on its port; `None` when
    /// the port is taken or the candidate has ended
    fn start(candidate: &stand_in::Candidate) -> Option<Both> {
        let pid = candidate.pid;
        if !stand_in::port_is_free(pid) {
            return None;
        }
        let b = Owned::start_on(pid)?;
        let name = stand_in::name_of(pid)?;
        Some(Both { pid, name, b })
    }

    /// The note for the PID: what proc does with it, and what the port is,
    /// with both names as proc reads them
    fn note(&self) -> String {
        let (p, b) = (self.pid, self.b.child.id());
        let held_by = stand_in::name_of(b).expect("the test's listener runs");
        format!(
            "note: {p} is PID {p} ({}); port {p} is :{p}, held by {held_by} (PID {b}): proc on :{p}",
            self.name
        )
    }
}

/// The exit code, stdout and stderr of `proc <args>`
fn run(args: &[&str]) -> (Option<i32>, String, String) {
    let out = proc_cmd().args(args).output().unwrap();
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    (out.status.code(), text(&out.stdout), text(&out.stderr))
}

/// The `note:` lines of stderr
fn notes(stderr: &str) -> Vec<&str> {
    stderr
        .lines()
        .filter(|line| line.starts_with("note:"))
        .collect()
}

/// The borrowed process ended during the check, so the test passes it over
#[derive(Debug)]
struct Gone;

/// `proc <args>` naming the borrowed process `pid`, or `Gone` when it found
/// nothing because that process has ended (exit 2, and `proc info` agrees). Any
/// other result, a failure included, is the test's to judge
fn run_borrowed(pid: u32, args: &[&str]) -> Result<(Option<i32>, String, String), Gone> {
    let result = run(args);
    if result.0 == Some(2) && stand_in::gone(pid) {
        return Err(Gone);
    }
    Ok(result)
}

/// The tip of `proc <args>`, human and `--json`: exit 4 both times, and the same
/// tip in stderr and in `error`
fn tips_of(args: &[&str]) -> (String, String) {
    let (code, _, stderr) = run(args);
    assert_eq!(code, Some(4), "proc {args:?}: {stderr}");
    let out = proc_cmd().args(args).arg("--json").output().unwrap();
    assert_eq!(out.status.code(), Some(4), "proc {args:?} --json");
    let json: Value = serde_json::from_slice(&out.stdout).unwrap();
    (
        stderr,
        json["error"].as_str().unwrap_or_default().to_string(),
    )
}

/// A number typed where a command goes names only the reading the machine has:
/// a port the test's listener holds, with no process of that PID, is the port
/// alone; and a PID the test owns names the PID alone, unless something listens
/// on that number as a port. Both readings when neither is there are rows 39,
/// 167 and 180
#[test]
fn a_number_names_only_the_reading_the_machine_has() {
    let owned = Owned::start_with_no_pid_as_its_port();
    let port = owned.port.to_string();
    for args in [vec![port.as_str()], vec!["who", port.as_str()]] {
        let (stderr, error) = tips_of(&args);
        for text in [&stderr, &error] {
            assert!(
                text.contains(&format!("what is on port {port}: proc on :{port}")),
                "proc {args:?}: {text}"
            );
            assert!(
                !text.contains(&format!("PID {port}")),
                "proc {args:?}: {text}"
            );
        }
    }

    drop(owned);

    // the PID alone: a live PID up to 65535 (the test's own may be higher,
    // and a higher number has no port reading) whose number nothing listens
    // on. Youngest first: rows 183 and 184, which run alongside, bind the
    // oldest candidates' numbers as ports, and then the tip rightly names
    // both. A stand-in that ends, or whose number a listener took, mid-check
    // is passed over for the next
    for candidate in stand_in::candidates().iter().rev().take(stand_in::TRIES) {
        let pid = candidate.pid;
        if !stand_in::port_is_free(pid) {
            continue;
        }
        let typed = pid.to_string();
        let (stderr, error) = tips_of(&[typed.as_str()]);
        if stand_in::gone(pid) || !stand_in::port_is_free(pid) {
            proc_cli::err_println!(
                "PID reading: PID {pid} ended or its port was taken, passed over"
            );
            continue;
        }
        for text in [&stderr, &error] {
            assert!(
                text.contains(&format!("PID {pid}: proc on {pid}")),
                "proc {pid}: {text}"
            );
            assert!(!text.contains(&format!("port {pid}")), "proc {pid}: {text}");
        }
        return;
    }
    proc_cli::err_println!("PID reading: no lasting PID from 1024 to 65535 with a free port");
}

/// Rows 183 and 184: a number that is a live PID and a port another process
/// holds. proc reads it as the PID, as always; `on` and the preview of a
/// command that changes processes say what the port is, people only. A
/// stand-in that ends mid-check is passed over for the next; where none lasts
/// (none from 1024 to 65535, or all end, as in a build sandbox where every
/// process is young), a partial check: a number with one reading gets no note
#[test]
fn a_number_that_is_a_pid_and_another_process_s_port_says_both() {
    for candidate in stand_in::candidates().iter().take(stand_in::TRIES) {
        let Some(both) = Both::start(candidate) else {
            continue;
        };
        let (pid, name, b) = (both.pid, both.name.clone(), both.b.child.id());
        match full_check(both) {
            Ok(()) => {
                proc_cli::err_println!(
                    "both readings: full check, PID {pid} ({name}) and port :{pid} held by PID {b}"
                );
                return;
            }
            Err(Gone) => {
                proc_cli::err_println!("both readings: PID {pid} ({name}) ended, passed over");
            }
        }
    }
    proc_cli::err_println!("both readings: partial check, no lasting PID from 1024 to 65535");
    let own = Owned::start();
    let pid = own.child.id().to_string();
    for args in [vec!["on", &pid], vec!["kill", &pid, "--dry-run"]] {
        let (code, _, stderr) = run(&args);
        assert_eq!(code, Some(0), "{stderr}");
        assert!(notes(&stderr).is_empty(), "{stderr}");
    }
}

/// The checks of rows 183 and 184 on `both`; `Gone` when the borrowed process
/// ends on the way
fn full_check(both: Both) -> Result<(), Gone> {
    let a = both.pid.to_string();
    let note = both.note();
    let pid = both.pid;
    let run = move |args: &[&str]| run_borrowed(pid, args);

    // row 183: `on` shows the PID's card, and the note
    let (code, stdout, stderr) = run(&["on", &a])?;
    assert_eq!(code, Some(0), "{stderr}");
    assert!(stdout.contains(&format!("(PID {a})")), "{stdout}");
    assert!(!stdout.contains("note:"), "{stdout}");
    assert_eq!(notes(&stderr), [note.as_str()], "{stderr}");
    let (code, stdout, stderr) = run(&["on", &a, "--json"])?;
    assert_eq!(code, Some(0), "{stderr}");
    let json: Value = serde_json::from_str(&stdout).expect("one JSON document");
    assert_eq!(json["process"]["pid"], both.pid, "{json}");
    assert!(notes(&stderr).is_empty(), "{stderr}");
    // several targets: each card, and no note
    let port = format!(":{a}");
    let (code, stdout, stderr) = run(&["on", &a, &port])?;
    assert_eq!(code, Some(0), "{stderr}");
    assert!(stdout.contains(&format!("(PID {a})")), "{stdout}");
    assert!(notes(&stderr).is_empty(), "{stderr}");

    // row 184: the dry run previews the PID, and says the other reading; with
    // --yes too, since a dry run asks nothing and shows the preview all the same
    let (code, stdout, stderr) = run(&["kill", &a, "--dry-run"])?;
    assert_eq!(code, Some(0), "{stderr}");
    assert!(stdout.contains("Dry run: would kill 1 process"), "{stdout}");
    assert_eq!(notes(&stderr), [note.as_str()], "{stderr}");
    let (code, stdout, stderr) = run(&["kill", &a, "--dry-run", "--yes"])?;
    assert_eq!(code, Some(0), "{stderr}");
    assert!(stdout.contains("Dry run: would kill 1 process"), "{stdout}");
    assert_eq!(notes(&stderr), [note.as_str()], "{stderr}");
    for verb in ["stop", "freeze", "thaw", "unstick"] {
        let (code, _, stderr) = run(&[verb, &a, "--dry-run"])?;
        // freeze and thaw are not supported on Windows: no preview there
        let unsupported = cfg!(windows) && matches!(verb, "freeze" | "thaw");
        let expected = if unsupported {
            vec![]
        } else {
            vec![note.as_str()]
        };
        assert_eq!(notes(&stderr), expected, "{verb} {code:?}: {stderr}");
    }
    let (code, stdout, stderr) = run(&["kill", &a, "--dry-run", "--json"])?;
    assert_eq!(code, Some(0), "{stderr}");
    let json: Value = serde_json::from_str(&stdout).expect("one JSON document");
    assert_eq!(json["processes"][0]["pid"], both.pid, "{json}");
    assert!(notes(&stderr).is_empty(), "{stderr}");

    // the listener by name, and the port itself: one reading each
    let name = stand_in::name_of(both.b.child.id()).expect("the listener runs");
    let dir = both.b.dir.path().to_string_lossy().into_owned();
    let (code, _, stderr) = run(&["kill", &name, "--in", &dir, "--dry-run"])?;
    assert_eq!(code, Some(0), "{stderr}");
    assert!(notes(&stderr).is_empty(), "{stderr}");
    let (code, stdout, stderr) = run(&["kill", &port, "--dry-run"])?;
    assert_eq!(code, Some(0), "{stderr}");
    assert!(
        stdout.contains(&format!("{}", both.b.child.id())),
        "{stdout}"
    );
    assert!(notes(&stderr).is_empty(), "{stderr}");

    // once nobody else holds the port, the number has one reading again
    drop(both.b);
    let (code, _, stderr) = run(&["kill", &a, "--dry-run"])?;
    assert_eq!(code, Some(0), "{stderr}");
    assert!(notes(&stderr).is_empty(), "{stderr}");
    Ok(())
}

/// A stand-in that ends during the check is passed over, never a failure; a
/// command that fails while the stand-in still runs is the test's to report
#[test]
fn a_borrowed_process_that_ends_is_passed_over() {
    // a process of the test's own, ended before the check's first step
    let ending = Owned::start();
    let pid = ending.child.id();
    let name = stand_in::name_of(pid).expect("it runs");
    let both = Both {
        pid,
        name,
        b: Owned::start(),
    };
    drop(ending);
    assert!(matches!(full_check(both), Err(Gone)));
    // not found while it runs (a guard rules it out): no Gone
    let running = Owned::start();
    let pid = running.child.id();
    let typed = pid.to_string();
    let found = run_borrowed(pid, &["on", &typed, "--by", "no-such-name"]);
    assert!(matches!(found, Ok((Some(2), _, _))), "{found:?}");
    // a process the test started is never borrowed (this says something when
    // its PID is from 1024 to 65535, where it would otherwise be a candidate)
    let candidates = stand_in::candidates();
    assert!(candidates.iter().all(|c| c.pid != pid), "{candidates:?}");
}

/// Row 184 under `--yes`: no preview, so no note, and the number is the PID
/// it always was: only that process ends. It kills, so the process is the
/// test's own; when its PID is no port (above 65535) or the port is taken,
/// this is a partial check: only that process ends, and nothing is said. That
/// `--yes` reads no port table is proven by the unit tests in src/ui/output.rs
#[test]
fn yes_acts_on_the_pid_and_says_nothing_more() {
    let mut a = Owned::start();
    let pid = a.child.id();
    let b = u16::try_from(pid).ok().and_then(|_| Owned::start_on(pid));
    let check = if b.is_some() { "full" } else { "partial" };
    proc_cli::err_println!("--yes: {check} check, PID {pid}");
    let (code, _, stderr) = run(&["kill", &pid.to_string(), "--yes"]);
    assert_eq!(code, Some(0), "{stderr}");
    assert!(notes(&stderr).is_empty(), "{stderr}");
    let status = a.child.wait().unwrap();
    assert!(!status.success());
    if let Some(mut b) = b {
        assert!(
            b.child.try_wait().unwrap().is_none(),
            "the port's holder lives on"
        );
    }
}
