//! What proc says when someone types a spelling from another tool, or a typo
//!
//! A guess can change what proc *says*, never what it *does* and never which
//! processes a target selects. This module holds the table of guesses
//! ([`GUESSES`]), the shape of a word as a target ([`shape_of`]), the gate that
//! lets only a real typo ([`typo_tip`]) become a "did you mean", and the plain
//! `Usage:` line of a command ([`plain_usage`]).

use crate::cli::Cli;
use crate::core::port::{holders_in, PortInfo, Unseen, UnseenPort};
use crate::core::target::{comma_notice, shell_word};
use crate::core::{escape_control, shared_signal_name, Process};
use crate::error::{ProcError, Result};
use clap::error::ErrorKind;
use clap::CommandFactory;
use std::path::Path;

/// What proc does with a guess
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// The spelling runs, and proc says what it did
    Works,
    /// The line fails, and the error teaches proc's spelling
    Teaches,
    /// The line fails with a plain error: no tip beats a wrong tip
    Plain,
}

/// What a word looks like as a target
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// `:3000`
    Port,
    /// A number from 1 to 65535: a PID to proc
    Number,
    /// A number above 65535: can't be a port
    BigNumber,
    /// `3000/tcp`, `tcp:3000`, `host:3000`
    PortForm,
    /// `3000-3005`
    PortRange,
    /// Anything else
    Name,
}

/// What was typed, for a row of the table
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Typed {
    /// `proc lsof ...`
    Verb(&'static str),
    /// A flag matched on the raw token: `-KILL`, `-tlnp`, `-15`
    Flag {
        /// The command it was typed after
        cmd: &'static str,
        /// The flag, as typed
        flag: &'static str,
    },
    /// A value of a flag: `--sort -cpu`, `--sort rss`
    Value {
        /// The command it was typed after
        cmd: &'static str,
        /// The flag the value was given to
        flag: &'static str,
        /// The value, as typed
        value: &'static str,
    },
    /// A positional the command does not take: `proc ports 3000`
    Extra {
        /// The command that does not take it
        cmd: &'static str,
        /// What the extra word looks like
        shape: Shape,
    },
    /// A command's alias with no target: `proc i`
    NoTarget {
        /// The alias that was typed alone
        alias: &'static str,
    },
    /// `proc 3000`, `proc node`
    Bare(Shape),
    /// A target that matched nothing
    Target(Shape),
    /// A name that matched nothing: `aux`, `ax`, `axu`, `auxf`, `auxww`
    Name(&'static str),
}

/// What was typed around the matched token, as the user typed it
#[derive(Debug, Clone, Copy)]
pub struct Context<'a> {
    /// The tokens after the matched one
    pub args: &'a [String],
    /// The tokens between the command and the matched flag: empty for a verb, a
    /// bare word and an extra word, which come first
    pub before: &'a [String],
    /// The command the flag was typed after, by the name it is told by: its own
    /// name, or `ps`, the one alias people type as another tool. Empty for a
    /// row that is not a flag or a value
    pub cmd: &'a str,
}

impl<'a> Context<'a> {
    /// A context of the tokens after a verb, a bare word or an extra word
    pub const fn after(args: &'a [String]) -> Self {
        Context {
            args,
            before: &[],
            cmd: "",
        }
    }

    /// The first argument that names a port: `:3000`, `3000/tcp`, `tcp:3000`,
    /// `host:3000`
    pub fn port(&self) -> Option<u16> {
        self.args.iter().find_map(|arg| port_of(arg))
    }

    /// The first argument that is a number: a PID to proc
    pub fn pid(&self) -> Option<u32> {
        self.args
            .iter()
            .filter(|arg| matches!(shape_of(arg), Shape::Number | Shape::BigNumber))
            .find_map(|arg| arg.parse().ok())
    }

    /// The first argument that is a name, not a flag
    pub fn name(&self) -> Option<&str> {
        self.args
            .iter()
            .find(|arg| !arg.starts_with('-') && shape_of(arg) == Shape::Name)
            .map(String::as_str)
    }

    /// Whether the flag was typed, exactly as given, before or after the
    /// matched token
    pub fn has(&self, flag: &str) -> bool {
        self.before.iter().chain(self.args).any(|arg| arg == flag)
    }

    /// Whether the short flag `letter` was typed, alone (`-f`) or in a cluster
    /// of short flags (`-fl`), before or after the matched token
    pub fn short(&self, letter: char) -> bool {
        self.before
            .iter()
            .chain(self.args)
            .any(|arg| cluster_letters(arg).is_some_and(|letters| letters.contains(letter)))
    }
}

/// The letters of a cluster of short flags: `-` followed by ASCII letters and
/// nothing else (`-fl` is `f` and `l`). A long flag, an address (`-iTCP:3000`)
/// and a number (`-9`) are no cluster
fn cluster_letters(arg: &str) -> Option<&str> {
    arg.strip_prefix('-')
        .filter(|letters| !letters.is_empty() && letters.bytes().all(|b| b.is_ascii_alphabetic()))
}

/// One guess: what was typed, what proc does, where it comes from and what it says
pub struct Guess {
    /// What was typed
    pub typed: Typed,
    /// What proc does with it
    pub answer: Answer,
    /// The tool the spelling comes from: `lsof -i :3000`, `kill-port`, `ps aux`
    pub from: &'static str,
    /// The tip or note, built from the user's own values
    pub says: fn(&Context) -> String,
}

/// A row that teaches: the line fails and the error names proc's spelling
const fn teaches(typed: Typed, from: &'static str, says: fn(&Context) -> String) -> Guess {
    Guess {
        typed,
        answer: Answer::Teaches,
        from,
        says,
    }
}

/// A row that works: the spelling runs and proc says what it did
const fn works(typed: Typed, from: &'static str, says: fn(&Context) -> String) -> Guess {
    Guess {
        typed,
        answer: Answer::Works,
        from,
        says,
    }
}

/// A row for a flag typed after a command: `kill --port 3000`
const fn flag(
    cmd: &'static str,
    flag: &'static str,
    from: &'static str,
    says: fn(&Context) -> String,
) -> Guess {
    teaches(Typed::Flag { cmd, flag }, from, says)
}

/// A row for a value given to a flag: `list --sort rss`
const fn value(
    cmd: &'static str,
    flag: &'static str,
    value: &'static str,
    from: &'static str,
    says: fn(&Context) -> String,
) -> Guess {
    teaches(Typed::Value { cmd, flag, value }, from, says)
}

/// Every guess proc answers, one row each.
///
/// What a row's [`Context`] holds depends on how it was typed: for a [`Typed::Verb`]
/// it is every token after the verb; for a [`Typed::Bare`] and a
/// [`Typed::Extra`] it starts at the word itself, which is the target.
pub const GUESSES: &[Guess] = &[
    // Free a port, kill what is on a port
    teaches(Typed::Verb("fuser"), "fuser -k 3000/tcp", fuser),
    teaches(Typed::Verb("kill-port"), "kill-port 3000", kill_port),
    teaches(Typed::Verb("killall"), "killall node", killall),
    teaches(Typed::Verb("pkill"), "pkill -f node", pkill),
    // What is on a port, who holds it
    teaches(Typed::Verb("what"), "what :3000", lookup),
    teaches(Typed::Verb("who"), "who 3000", lookup),
    teaches(Typed::Verb("whois"), "whois :3000", lookup),
    teaches(Typed::Verb("find"), "find node", lookup),
    teaches(Typed::Verb("search"), "search node", lookup),
    teaches(Typed::Verb("grep"), "ps | grep node", grep),
    teaches(Typed::Verb("show"), "show 1", about),
    teaches(Typed::Verb("pid"), "pid 1234", about),
    teaches(Typed::Verb("lsof"), "lsof -i :3000", lsof),
    teaches(Typed::Verb("netstat"), "netstat -tlnp", listening),
    teaches(Typed::Verb("ss"), "ss -tlnp", listening),
    teaches(Typed::Verb("port"), "port 3000", port),
    teaches(
        Typed::Extra {
            cmd: "ports",
            shape: Shape::Number,
        },
        "ports 3000",
        ports_extra,
    ),
    teaches(
        Typed::Extra {
            cmd: "ports",
            shape: Shape::Port,
        },
        "ports :3000",
        ports_extra,
    ),
    // Kill by name
    teaches(Typed::Verb("pgrep"), "pgrep -f node", pgrep),
    teaches(Typed::Verb("pause"), "pause node", pause),
    teaches(Typed::Verb("resume"), "resume node", resume),
    // List, filter, monitor
    teaches(Typed::NoTarget { alias: "i" }, "i", info_alone),
    teaches(Typed::Verb("htop"), "htop -p 1", htop),
    teaches(Typed::Verb("pstree"), "pstree", tree),
    teaches(Typed::Verb("procs"), "procs node", procs),
    teaches(Typed::Verb("portview"), "portview 3000", portview),
    // Windows: only the switches of each tool's tldr page, and for the
    // PowerShell cmdlets the parameters of Microsoft's examples. Verbs match
    // ignoring case
    teaches(Typed::Verb("taskkill"), "taskkill /PID 1234 /F", taskkill),
    teaches(Typed::Verb("tasklist"), "tasklist", tasklist),
    teaches(
        Typed::Verb("stop-process"),
        "Stop-Process -Name node -Force",
        stop_process,
    ),
    teaches(
        Typed::Verb("get-process"),
        "Get-Process -Name node",
        get_process,
    ),
    // Bare forms
    teaches(Typed::Bare(Shape::Number), "proc 3000", lookup),
    teaches(Typed::Bare(Shape::Name), "proc node", lookup),
    // Flags and values: free a port, kill what is on a port
    flag("kill", "--port", "kill-port --port 3000", port_is_a_target),
    flag("kill", "-p", "pkill -p 3000", kill_p),
    flag("kill", "--pid", "kill --pid 1", pid_is_the_number),
    flag("free", "-k", "fuser -k 3000/tcp", free_k),
    flag("free", "--port", "kill-port --port 3000", port_is_a_target),
    // What is on a port, who holds it
    flag("on", "--port", "lsof --port 3000", port_is_a_target),
    flag("on", "-i", "lsof -i :3000", in_is_a_directory),
    flag("ports", "--port", "netstat --port 3000", ports_port),
    flag("ports", "-tlnp", "ss -tlnp", ports_tlnp),
    flag(
        "ports",
        "--listening",
        "netstat --listening",
        ports_listening,
    ),
    flag("ports", "--tcp", "netstat --tcp", ports_tcp),
    flag("ports", "-a", "netstat -a", ports_listening),
    flag("ports", "-n", "netstat -n", ports_n),
    flag("list", "--port", "list --port 3000", no_port_filter),
    flag("list", "--pid", "ps --pid 1", pid_is_a_target_info),
    flag("list", "--listening", "netstat --listening", list_listening),
    flag("by", "--port", "by --port 3000", no_port_filter),
    flag("by", "--pid", "pgrep --pid 1", pid_is_a_target_info),
    flag("by", "--listening", "netstat --listening", list_listening),
    flag("in", "--port", "in --port 3000", no_port_filter),
    flag("for", "--port", "for --port 3000", no_port_filter),
    flag("watch", "--port", "top --port 3000", no_port_filter),
    // Kill by name
    flag("kill", "--name", "kill --name node", name_is_a_target),
    flag("list", "--name", "list --name node", name_is_a_target),
    flag("by", "--name", "by --name node", name_is_a_target),
    // PowerShell's aliases: kill is Stop-Process, ps is Get-Process
    flag("kill", "-Id", "kill -Id 1234", kill_id_parameter),
    flag("kill", "-Name", "kill -Name node", kill_name_parameter),
    flag("list", "-Name", "ps -Name node", list_name_parameter),
    flag("list", "-Id", "ps -Id 1234", list_id_parameter),
    flag("kill", "--all", "kill --all node", all_is_a_name),
    flag("kill", "-f", "pkill -f node", whole_command_line),
    flag("by", "-f", "pgrep -f node", whole_command_line),
    // Signals
    flag("kill", "-KILL", "kill -KILL 1", kill_signal_name),
    flag("kill", "-SIGKILL", "kill -SIGKILL 1", kill_signal_name),
    flag("kill", "-s", "kill -s KILL 1", kill_s),
    flag("kill", "-STOP", "kill -STOP 1", kill_stop),
    flag("kill", "-SIGSTOP", "kill -SIGSTOP 1", kill_stop),
    flag("kill", "-CONT", "kill -CONT 1", kill_cont),
    flag("kill", "-SIGCONT", "kill -SIGCONT 1", kill_cont),
    flag("kill", "--force", "kill --force 1", kill_force),
    flag("stop", "--force", "stop --force node", stop_force),
    flag("stop", "-9", "stop -9 node", stop_9),
    flag("stop", "-s", "kill -s TERM 1", stop_s),
    // Signals that run: proc kill always sends KILL, so naming KILL changes
    // nothing, and the spelling is hidden from --help and the completions
    works(
        Typed::Flag {
            cmd: "kill",
            flag: "-9",
        },
        "kill -9 1",
        kill_9,
    ),
    works(
        Typed::Flag {
            cmd: "kill",
            flag: "--signal",
        },
        "kill --signal KILL 1",
        kill_signal,
    ),
    // `stop --signal` takes the numbers every Unix shares and names the signal
    works(
        Typed::Flag {
            cmd: "stop",
            flag: "--signal",
        },
        "kill -s 9 1",
        stop_signal,
    ),
    // List, filter, monitor
    flag("list", "-ef", "ps -ef", lists_everything),
    flag("list", "-e", "ps -e", lists_everything),
    flag("list", "-A", "ps -A", lists_everything),
    flag("list", "-ax", "ps -ax", lists_everything),
    flag("list", "-a", "ps -a", lists_everything),
    flag("list", "--all", "ps --all", lists_everything),
    flag("list", "-C", "ps -C node", ps_c),
    flag("list", "-f", "ps -f", list_f),
    value("list", "--sort", "-cpu", "ps --sort -cpu", sort_minus_cpu),
    value("list", "--sort", "rss", "ps --sort rss", sort_rss),
    flag("list", "--top", "ps --top 5", first_rows),
    flag("list", "--head", "ps --head 5", first_rows),
    flag("list", "--tree", "ps --tree", tree_flag),
    flag("info", "-p", "lsof -p 1", pid_is_a_target_info),
    flag("watch", "-p", "top -p 1", pid_is_a_target_watch),
    value("watch", "-o", "cpu", "top -o cpu", top_o_cpu),
    value("watch", "-o", "mem", "top -o mem", top_o_mem),
    flag("list", "-r", "ps -r", ps_r),
    flag("list", "-m", "ps -m", ps_m),
    value("list", "-o", "ppid=", "ps -o ppid= -p 1", ps_o_ppid),
    // A name that is no process: what `ps` takes as its flags, read by proc as a
    // name (`list` and `by` say so under the answer they already give)
    works(Typed::Name("aux"), "ps aux", ps_flags_as_a_name),
    works(Typed::Name("ax"), "ps ax", ps_flags_as_a_name),
    works(Typed::Name("axu"), "ps axu", ps_flags_as_a_name),
    works(Typed::Name("auxf"), "ps auxf", ps_flags_as_a_name),
    works(Typed::Name("auxww"), "ps auxww", ps_flags_as_a_name),
];

/// What the first word that names something points at, as typed
enum Reading<'a> {
    /// `:3000`, `3000/tcp`, `tcp:3000`, `host:3000`
    Port(u16),
    /// A number: a PID to proc, and a port to another tool
    Number(u64),
    /// A name
    Name(&'a str),
}

/// What the line's one target word points at: a port, a number or a name. A
/// flag is no word, unless it carries the port itself (`-i:3000`). Two words
/// (`who am i`), a path (`find /var/log`, `find .`) and a range name nothing a
/// lookup can spell, so they get no reading: no tip beats a wrong tip
fn reading<'a>(context: &Context<'a>) -> Option<Reading<'a>> {
    let words: Vec<&String> = context
        .args
        .iter()
        .filter(|arg| !arg.starts_with('-'))
        .collect();
    let word = match words.as_slice() {
        [] => {
            return context
                .args
                .iter()
                .find_map(|arg| port_of(arg))
                .map(Reading::Port)
        }
        [word] => word.as_str(),
        _ => return None,
    };
    if let Some(port) = port_of(word) {
        return Some(Reading::Port(port));
    }
    match shape_of(word) {
        Shape::Number | Shape::BigNumber => word.parse().ok().map(Reading::Number),
        Shape::Name if !is_a_path(word) => Some(Reading::Name(word)),
        _ => None,
    }
}

/// Whether a word is a path: `.`, `./app`, `/var/log`, `..\\app`. A path is
/// `proc in` or `proc for`, never a name
fn is_a_path(word: &str) -> bool {
    word.starts_with('.') || word.contains('/') || word.contains('\\')
}

/// The caveat for a port spelled as UDP (`53/udp`, `udp:53`, `-i udp:53`,
/// `--method=udp`): proc sees TCP ports only, so its answer is not about it
fn tcp_only(context: &Context) -> &'static str {
    let udp = context.args.iter().any(|arg| {
        let arg = arg.to_ascii_lowercase();
        arg == "udp" || arg.ends_with("=udp") || arg.ends_with("/udp") || arg.contains("udp:")
    });
    if udp {
        "; proc sees TCP ports only"
    } else {
        ""
    }
}

/// Whether the line has a flag other than the ones given and proc's own
/// `--json` and `--dry-run`, typed before the matched token or after it: a flag
/// this tip cannot read changes what the line meant, so the tip says nothing.
/// A cluster of short flags is read as its letters (`-fl` is known when `-f`
/// and `-l` are), and `--flag=value` is the flag
fn has_other_flag(context: &Context, known: &[&str]) -> bool {
    let known_letter = |letter: char| known.iter().any(|flag| *flag == format!("-{letter}"));
    context.before.iter().chain(context.args).any(|arg| {
        let name = if arg.starts_with("--") {
            arg.split('=').next().unwrap_or(arg)
        } else {
            arg.as_str()
        };
        arg.starts_with('-')
            && !known.contains(&name)
            && !is_proc_flag(name)
            && !cluster_letters(arg).is_some_and(|letters| letters.chars().all(known_letter))
    })
}

/// A flag proc has on every command that changes processes or prints JSON
fn is_proc_flag(arg: &str) -> bool {
    matches!(arg, "--json" | "-j" | "--dry-run")
}

/// The words that are not flags, as a command line would need them
fn target_words(context: &Context) -> Vec<String> {
    context
        .args
        .iter()
        .filter(|arg| !arg.starts_with('-'))
        .map(|arg| shell_word(arg))
        .collect()
}

/// The ports a line names, in the order typed: a bare number is a port to the
/// tools that take one (`kill-port 3000`)
fn ports_typed(context: &Context) -> Vec<u16> {
    context
        .args
        .iter()
        .filter(|arg| !arg.starts_with('-'))
        .filter_map(|arg| match shape_of(arg) {
            Shape::Number => arg.parse().ok(),
            _ => port_of(arg),
        })
        .collect()
}

/// `who 3000`, `find node`, `proc 3000`: what the first word points at
fn lookup(context: &Context) -> String {
    match reading(context) {
        Some(Reading::Port(port)) => {
            format!("{}{}", port_reading(u64::from(port)), tcp_only(context))
        }
        Some(Reading::Number(n)) if n <= 65535 => two_readings(n),
        Some(Reading::Number(n)) => pid_reading(n),
        Some(Reading::Name(name)) => {
            let name = shell_word(name);
            format!("processes named {name}: proc by {name}")
        }
        None => String::new(),
    }
}

/// [`lookup`]'s tip for a number that can be a port or a PID: both readings.
/// [`parse_error_tip_here`] narrows it to the one the machine has
fn two_readings(n: u64) -> String {
    format!("port {n}: proc on :{n}; PID {n}: proc on {n}")
}

/// [`lookup`]'s tip for a number read as a port
fn port_reading(n: u64) -> String {
    format!("what is on port {n}: proc on :{n}")
}

/// [`lookup`]'s tip for a number read as a PID
fn pid_reading(n: u64) -> String {
    format!("PID {n}: proc on {n}")
}

/// `show 1`, `pid 1234`: everything about what the first word points at
fn about(context: &Context) -> String {
    match reading(context) {
        Some(Reading::Port(port)) => {
            format!(
                "everything about what holds port {port}: proc info :{port}{}",
                tcp_only(context)
            )
        }
        Some(Reading::Number(n)) => format!("everything about PID {n}: proc info {n}"),
        Some(Reading::Name(name)) => {
            let name = shell_word(name);
            format!("everything about {name}: proc info {name}")
        }
        None => String::new(),
    }
}

/// `fuser 3000/tcp`, `fuser -k 3000/tcp`, `fuser /etc/hosts`. The port form is
/// read first, with the flags tldr's page gives it, `-k` (`--kill`) and `-v`
/// (`--verbose`): a signal (`-HUP`), `-s` or any other flag gets no tip, since
/// it changes what the line meant and `proc free` kills. A file is read only
/// with the flags `fuser` has on tldr's page: `-k` or `-m` with a file gets no
/// tip
fn fuser(context: &Context) -> String {
    let Some(port) = context.port() else {
        return fuser_file(context);
    };
    if has_other_flag(context, &["-k", "--kill", "-v", "--verbose"]) {
        return String::new();
    }
    let tcp_only = tcp_only(context);
    if context.short('k') || context.has("--kill") {
        format!("what holds port {port}, killed and checked free: proc free :{port}{tcp_only}")
    } else {
        format!("what holds port {port}: proc on :{port}{tcp_only}")
    }
}

/// `fuser /etc/hosts`, `fuser -v /etc/hosts`: who has a file open
fn fuser_file(context: &Context) -> String {
    if has_other_flag(context, &["-v"]) {
        return String::new();
    }
    let words: Vec<&String> = context
        .args
        .iter()
        .filter(|arg| !arg.starts_with('-'))
        .collect();
    match words.as_slice() {
        [file] => file_open(file, false),
        _ => String::new(),
    }
}

/// Who has a file open: `proc for <file>`. A word that is no file name (a number
/// is a PID to proc) gets no tip. `pids` adds that the PIDs are in the JSON
fn file_open(file: &str, pids: bool) -> String {
    if shape_of(file) != Shape::Name {
        return String::new();
    }
    let pids = if pids {
        " (the PIDs are in its --json)"
    } else {
        ""
    };
    format!("what has a file open: proc for {}{pids}", shell_word(file))
}

/// `kill-port 3000 4000`, `kill-port 3000 --method udp`: a flag the tool's page
/// does not have (`--verbose`) gets no tip. `portview kill 3000 --force` is read
/// the same
fn kill_port(context: &Context) -> String {
    if has_other_flag(context, &["--port", "--method", "--force"]) {
        return String::new();
    }
    let ports = ports_typed(context);
    let free: Vec<String> = ports.iter().map(|port| format!(":{port}")).collect();
    let what = match ports.as_slice() {
        [] => return String::new(),
        [port] => format!("what holds port {port}"),
        _ => "what holds each port".to_string(),
    };
    format!(
        "{what}, killed and checked free: proc free {}{}",
        free.join(" "),
        tcp_only(context)
    )
}

/// `portview 3000`, `portview node`, `portview kill 3000`
fn portview(context: &Context) -> String {
    if context.args.first().is_some_and(|word| word == "kill") {
        kill_port(context)
    } else {
        lookup(context)
    }
}

/// `killall node`: TERM, which is `stop`; KILL is `kill`
fn killall(context: &Context) -> String {
    send_term(context, "killall", false)
}

/// `pkill node`, `pkill -f node`
fn pkill(context: &Context) -> String {
    send_term(context, "pkill", true)
}

/// A name and a signal: the signal table says what proc does for it. TERM
/// (the default, `-15`, `-TERM`) is `proc stop`, KILL is `proc kill`, STOP is
/// `proc freeze` and CONT is `proc thaw`. `killall -i` asks first, which is what
/// `proc stop` does. A flag the tip cannot read (another signal, `-u root`)
/// leaves the line without a tip
fn send_term(context: &Context, tool: &str, takes_f: bool) -> String {
    let signal_token = context
        .args
        .iter()
        .find(|arg| signal_reading(arg).is_some() && arg.starts_with('-'))
        .map(String::as_str);
    let mut known = vec![if takes_f { "-f" } else { "-i" }];
    known.extend(signal_token);
    let Some(name) = context.name().filter(|_| !has_other_flag(context, &known)) else {
        return String::new();
    };
    let name = shell_word(name);
    let signal = signal_token.and_then(signal_reading);
    let whole_line = takes_f && context.has("-f");
    if !takes_f && context.has("-i") {
        return match signal {
            None => format!(
                "proc stop asks before it stops anything; -y skips the question: proc stop {name}"
            ),
            Some(_) => String::new(),
        };
    }
    // the flags as typed, in the order typed: the signal's own spelling is
    // named for KILL only, where it is what the tip is about
    let typed = |with_signal: bool| {
        context
            .args
            .iter()
            .filter(|arg| (with_signal && Some(arg.as_str()) == signal_token) || *arg == "-f")
            .fold(tool.to_string(), |said, arg| format!("{said} {arg}"))
    };
    match signal {
        Some(SignalReading::Stop | SignalReading::Cont) if whole_line => String::new(),
        Some(SignalReading::Stop) => freeze_says(&name),
        Some(SignalReading::Cont) => thaw_says(&name),
        Some(SignalReading::Kill) if whole_line => format!(
            "{name} anywhere in the command line, sent KILL like {}: proc kill {name} --cmd",
            typed(true)
        ),
        Some(SignalReading::Kill) => format!(
            "every process named {name}, sent KILL like {}: proc kill {name}",
            typed(true)
        ),
        _ if whole_line => format!(
            "{name} anywhere in the command line, like {}: proc stop {name} --cmd (proc kill {name} --cmd sends KILL)",
            typed(false)
        ),
        _ => format!(
            "every process named {name}, sent TERM like {tool}: proc stop {name} (proc kill {name} sends KILL)"
        ),
    }
}

/// `pgrep node`, `pgrep -f node`, `pgrep -l node`, `pgrep -fl node`
fn pgrep(context: &Context) -> String {
    let Some(name) = context
        .name()
        .filter(|_| !has_other_flag(context, &["-f", "-l"]))
    else {
        return String::new();
    };
    let name = shell_word(name);
    if context.short('f') {
        format!("{name} anywhere in the command line, like pgrep -f: proc by {name} --cmd")
    } else {
        format!("processes named {name}: proc by {name}; part of a name or command line, like pgrep: proc by {name} --cmd")
    }
}

/// `grep node`, as in `ps | grep node`
fn grep(context: &Context) -> String {
    let Some(name) = context.name().filter(|_| !has_other_flag(context, &[])) else {
        return String::new();
    };
    let name = shell_word(name);
    format!(
        "{name} anywhere in the name or command line, like ps | grep {name}: proc by {name} --cmd"
    )
}

/// What an `-i` address of lsof names: `[46][protocol][@host][:port]`
#[derive(Debug, PartialEq, Eq)]
struct LsofAddress {
    /// The port, when the address has one
    port: Option<u16>,
    /// Whether the protocol is TCP
    tcp: bool,
}

/// An `-i` address of lsof, in any case (`TCP:3000`, `6TCP@[::1]:3000`,
/// `@localhost:3000`, `:3000`, `tcp`). `None` for what is no address
fn lsof_address(address: &str) -> Option<LsofAddress> {
    let rest = address
        .strip_prefix(|c: char| c == '4' || c == '6')
        .unwrap_or(address);
    let (protocol, rest) = rest.split_at(rest.find(['@', ':']).unwrap_or(rest.len()));
    let tcp = protocol.eq_ignore_ascii_case("tcp");
    if !tcp && !protocol.is_empty() && !protocol.eq_ignore_ascii_case("udp") {
        return None;
    }
    let after_host = match rest.strip_prefix('@') {
        Some(host) => match host.strip_prefix('[') {
            Some(bracketed) => &bracketed[bracketed.find(']')? + 1..],
            None => &host[host.find(':').unwrap_or(host.len())..],
        },
        None => rest,
    };
    let port = match after_host.strip_prefix(':') {
        Some(port) => Some(port_number(port)?),
        None if after_host.is_empty() => None,
        None => return None,
    };
    Some(LsofAddress { port, tcp })
}

/// What a line of lsof asks for, read from the flags `lsof` has on tldr's page
/// (`-n`, `-P`, `-t`, `-i`, `-s`, `-p`, `-c`, `+D`) and its file words
#[derive(Default)]
struct LsofLine<'a> {
    /// The port of an `-i` address
    port: Option<u16>,
    /// A TCP `-i` with no port, or `-sTCP:LISTEN`: the listening ports
    listening: bool,
    /// The PID of `-p`
    pid: Option<&'a str>,
    /// The name of `-c`
    command: Option<&'a str>,
    /// The directory of `+D`
    dir: Option<&'a str>,
    /// The words that are no flag and no flag's value
    files: Vec<&'a str>,
    /// `-t`: only the PIDs
    t: bool,
}

/// Read a line of lsof; `None` when it has a flag the tip cannot read, which
/// leaves the line without a tip
fn lsof_line(args: &[String]) -> Option<LsofLine<'_>> {
    let mut line = LsofLine::default();
    let mut words = args.iter().map(String::as_str).peekable();
    while let Some(arg) = words.next() {
        if is_proc_flag(arg) {
            continue;
        }
        if let Some(rest) = arg.strip_prefix("+D") {
            let dir = if rest.is_empty() { words.next()? } else { rest };
            if dir.starts_with(['-', '+']) {
                return None;
            }
            line.dir = Some(dir);
            continue;
        }
        let Some(letters) = arg.strip_prefix('-').filter(|l| !l.starts_with('-')) else {
            if arg.starts_with(['-', '+']) {
                return None;
            }
            line.files.push(arg);
            continue;
        };
        for (at, letter) in letters.char_indices() {
            let rest = &letters[at + letter.len_utf8()..];
            match letter {
                'n' | 'P' => {}
                't' => line.t = true,
                'i' => {
                    let address = if rest.is_empty() {
                        words
                            .next_if(|next| !next.starts_with(['-', '+']))
                            .unwrap_or("")
                    } else {
                        rest
                    };
                    if !address.is_empty() {
                        let address = lsof_address(address)?;
                        line.port = address.port;
                        line.listening |= address.tcp && address.port.is_none();
                    }
                    break;
                }
                's' => {
                    if !rest.eq_ignore_ascii_case("TCP:LISTEN") {
                        return None;
                    }
                    line.listening = true;
                    break;
                }
                'p' | 'c' => {
                    // a flag after `-p` is no PID: `-p` has no value, and the
                    // line is read without it
                    let value = if rest.is_empty() {
                        words.next_if(|next| !next.starts_with(['-', '+']))
                    } else {
                        Some(rest)
                    };
                    if letter == 'p' {
                        line.pid = value;
                    } else {
                        line.command = value;
                    }
                    break;
                }
                _ => return None,
            }
        }
    }
    Some(line)
}

/// `lsof -i :3000`, `lsof -nP -iTCP:3000 -sTCP:LISTEN`, `lsof -t -i :3000`,
/// `lsof -p 1`, `lsof -c node`, `lsof +D .`, `lsof /etc/hosts`. A flag it does
/// not read, or a line that asks for more than one kind of thing, gets no tip
fn lsof(context: &Context) -> String {
    let Some(line) = lsof_line(context.args) else {
        return String::new();
    };
    // the listening ports are a filter when a port is named, and a kind of
    // their own when it is not
    let kinds = [
        line.port.is_some(),
        line.listening && line.port.is_none(),
        line.pid.is_some(),
        line.command.is_some(),
        line.dir.is_some(),
        !line.files.is_empty(),
    ];
    if kinds.iter().filter(|kind| **kind).count() != 1 {
        return String::new();
    }
    if let Some(port) = line.port {
        let pids = if line.t {
            " (the PIDs are in its --json)"
        } else {
            ""
        };
        return format!(
            "what is on port {port}: proc on :{port}{pids}{}",
            tcp_only(context)
        );
    }
    if line.listening {
        return "the listening TCP ports with their process: proc ports".to_string();
    }
    if let Some(pid) = line.pid.filter(|pid| shape_of(pid) == Shape::Number) {
        return format!("PID {pid} with its open files and ports: proc info {pid}");
    }
    if let Some(name) = line
        .command
        .filter(|name| shape_of(name) == Shape::Name && !is_a_path(name))
    {
        let name = shell_word(name);
        return format!("{name} with its open files and ports: proc info {name}");
    }
    if let Some(dir) = line.dir {
        return format!(
            "what has a file open under a directory: proc for {} --recursive",
            shell_word(dir)
        );
    }
    match line.files.as_slice() {
        [file] => file_open(file, line.t),
        _ => String::new(),
    }
}

/// `netstat -tlnp`, `ss -tlnp`, `netstat -an`, `netstat -p tcp`: a tip needs a
/// letter that lists connections (`a`, `l`, `t`, `o`) or `-p` with a protocol.
/// The other letters it knows are `n`, `u`, `p`, `e`, `v` and `W`; any other
/// letter (`r`, `s`, `L`, `i`...), a word, or no letter at all gets no tip
fn listening(context: &Context) -> String {
    let mut lists = false;
    let mut rest = context.args.iter().peekable();
    while let Some(arg) = rest.next() {
        if is_proc_flag(arg) {
            continue;
        }
        let Some(letters) = cluster_letters(arg) else {
            return String::new();
        };
        for letter in letters.chars() {
            match letter {
                'a' | 'l' | 't' | 'o' => lists = true,
                'n' | 'u' | 'p' | 'e' | 'v' | 'W' => {}
                _ => return String::new(),
            }
        }
        let protocols = ["tcp", "tcp4", "tcp6", "udp", "udp4", "udp6"];
        if letters.ends_with('p')
            && rest
                .next_if(|word| protocols.contains(&word.to_ascii_lowercase().as_str()))
                .is_some()
        {
            lists = true;
        }
    }
    if lists {
        "the listening TCP ports with their process: proc ports".to_string()
    } else {
        String::new()
    }
}

/// `port 3000`, `port :3000`
fn port(context: &Context) -> String {
    match reading(context) {
        Some(Reading::Port(port)) => {
            format!(
                "port {port}: proc on :{port}; every port: proc ports{}",
                tcp_only(context)
            )
        }
        Some(Reading::Number(n)) if n <= 65535 => {
            format!("port {n}: proc on :{n}; every port: proc ports")
        }
        _ => String::new(),
    }
}

/// `ports 3000`, `ports :3000`
fn ports_extra(context: &Context) -> String {
    match reading(context) {
        Some(Reading::Port(port)) => {
            format!("proc ports lists every port; one port is proc on :{port}")
        }
        Some(Reading::Number(n)) => {
            format!("proc ports lists every port; one port is proc on :{n}")
        }
        _ => String::new(),
    }
}

/// `pause node`
fn pause(context: &Context) -> String {
    let words = target_words(context).join(" ");
    if words.is_empty() {
        return String::new();
    }
    format!("pausing is freeze: proc freeze {words} (proc thaw {words} resumes)")
}

/// `resume node`
fn resume(context: &Context) -> String {
    let words = target_words(context).join(" ");
    if words.is_empty() {
        return String::new();
    }
    format!("resuming is thaw: proc thaw {words}")
}

/// `i` with no target
fn info_alone(_context: &Context) -> String {
    "i is info, which needs a target: proc info node; processes in a directory are proc in ."
        .to_string()
}

/// `htop`, `htop -p 1`, `htop -t`
fn htop(context: &Context) -> String {
    let pid = context
        .args
        .iter()
        .skip_while(|arg| *arg != "-p")
        .nth(1)
        .filter(|value| shape_of(value) == Shape::Number);
    if let Some(pid) = pid {
        format!("PID {pid}, live: proc watch {pid}")
    } else if context.has("-t") {
        "the process tree: proc tree".to_string()
    } else {
        "a live view: proc watch (or proc top)".to_string()
    }
}

/// `pstree`
fn tree(_context: &Context) -> String {
    "the process tree: proc tree".to_string()
}

/// `procs`, `procs node`
fn procs(context: &Context) -> String {
    match context.name().filter(|_| !has_other_flag(context, &[])) {
        Some(name) => {
            let name = shell_word(name);
            format!("processes named {name}: proc by {name} (part of a name: --cmd)")
        }
        None => "every process: proc list".to_string(),
    }
}

/// The words that are not flags, before the matched flag and after it (without
/// the `skip` tokens that belong to the flag), as a command line would need them
fn words_around(context: &Context, skip: usize) -> String {
    context
        .before
        .iter()
        .chain(context.args.iter().skip(skip))
        .filter(|arg| !arg.starts_with('-'))
        .map(|arg| shell_word(arg))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The first name typed after the matched flag, else before it
fn name_around<'a>(context: &Context<'a>) -> Option<&'a str> {
    let named = |args: &'a [String]| {
        args.iter()
            .find(|arg| !arg.starts_with('-') && shape_of(arg) == Shape::Name && !is_a_path(arg))
            .map(String::as_str)
    };
    named(context.args).or_else(|| named(context.before))
}

/// `kill --port 3000`, `free --port 3000`, `on --port 3000`
fn port_is_a_target(context: &Context) -> String {
    let port = match reading(context) {
        Some(Reading::Port(port)) => u64::from(port),
        Some(Reading::Number(n)) if n <= 65535 => n,
        _ => return String::new(),
    };
    format!(
        "a port is a target, written :{port}: proc {} :{port}{}",
        context.cmd,
        tcp_only(context)
    )
}

/// `kill -p 3000`: a PID to pkill, a port to lsof
fn kill_p(context: &Context) -> String {
    match reading(context) {
        Some(Reading::Number(n)) if n <= 65535 => {
            format!("proc takes the target itself: PID {n} is {n}, port {n} is :{n}")
        }
        Some(Reading::Number(n)) => format!("a PID is a target, the number itself: proc kill {n}"),
        _ => port_is_a_target(context),
    }
}

/// `kill --pid 1`
fn pid_is_the_number(context: &Context) -> String {
    match reading(context) {
        Some(Reading::Number(n)) => format!("a PID is a target, the number itself: proc kill {n}"),
        _ => String::new(),
    }
}

/// The PID a flag was given, if it is a number
fn pid_after(context: &Context) -> Option<u64> {
    match reading(context) {
        Some(Reading::Number(n)) => Some(n),
        _ => None,
    }
}

/// `list --pid 1`, `by --pid 1`, `info -p 1`
fn pid_is_a_target_info(context: &Context) -> String {
    pid_after(context).map_or_else(String::new, |pid| {
        format!("a PID is a target: proc info {pid}")
    })
}

/// `top -p 1`
fn pid_is_a_target_watch(context: &Context) -> String {
    pid_after(context).map_or_else(String::new, |pid| {
        format!("a PID is a target: proc watch {pid}")
    })
}

/// `free -k 3000/tcp`
fn free_k(context: &Context) -> String {
    match reading(context) {
        Some(Reading::Port(port)) => format!(
            "free always kills what holds the port, like fuser -k: proc free :{port}{}",
            tcp_only(context)
        ),
        _ => String::new(),
    }
}

/// `on -i :3000`, `on -i :3000 -t`: `-i` is `--in`, a directory, to proc. Only
/// a value that is a port spelling is read; a directory is a directory
fn in_is_a_directory(context: &Context) -> String {
    let Some(port) = context.args.first().and_then(|value| port_of(value)) else {
        return String::new();
    };
    let (t, pids) = if context.has("-t") {
        (" -t", " (the PIDs are in its --json)")
    } else {
        ("", "")
    };
    format!(
        "-i is --in, a directory; lsof{t} -i :{port} is proc on :{port}{pids}{}",
        tcp_only(context)
    )
}

/// `ports --port 3000`
fn ports_port(context: &Context) -> String {
    match reading(context) {
        Some(Reading::Port(port)) => format!("one port is a target: proc on :{port}"),
        Some(Reading::Number(n)) if n <= 65535 => format!("one port is a target: proc on :{n}"),
        _ => String::new(),
    }
}

/// `ports -tlnp`
fn ports_tlnp(_context: &Context) -> String {
    "proc ports already lists listening TCP ports, as numbers, with their process (ss -tlnp)"
        .to_string()
}

/// `ports --listening`, `ports -a`
fn ports_listening(_context: &Context) -> String {
    "every port proc ports lists is a listening port: proc ports".to_string()
}

/// `ports --tcp`
fn ports_tcp(_context: &Context) -> String {
    "proc ports lists TCP ports only: proc ports".to_string()
}

/// `ports -n` with no value: `-n` is `--limit`, which takes one
fn ports_n(context: &Context) -> String {
    if context
        .args
        .first()
        .is_some_and(|arg| !arg.starts_with('-'))
    {
        return String::new();
    }
    "-n is --limit here; ports are always shown as numbers: proc ports".to_string()
}

/// `list --port 3000`, `by --port 3000`, `in --port 3000`, `watch --port 3000`
fn no_port_filter(context: &Context) -> String {
    let port = match reading(context) {
        Some(Reading::Port(port)) => u64::from(port),
        Some(Reading::Number(n)) if n <= 65535 => n,
        _ => return String::new(),
    };
    format!(
        "{} has no port filter; what is on port {port}: proc on :{port}{}",
        context.cmd,
        tcp_only(context)
    )
}

/// `ps aux`, `ps ax`, `ps axu`, `ps auxf`, `ps auxww`: the word is read as a
/// name. `list` already lists every process, and `by` is the one that does not
fn ps_flags_as_a_name(context: &Context) -> String {
    let name = context.name().unwrap_or_default();
    if context.cmd == "by" {
        format!("'{name}' is read as a name; proc list lists every process, like ps {name}")
    } else {
        format!(
            "'{name}' is read as a name; proc {} already lists every process, like ps {name}",
            context.cmd
        )
    }
}

/// `list --listening`, `by --listening`
fn list_listening(_context: &Context) -> String {
    "the listening ports: proc ports".to_string()
}

/// `kill --name node`, `list --name node`, `by --name node`
fn name_is_a_target(context: &Context) -> String {
    let Some(name) = name_around(context).map(shell_word) else {
        return String::new();
    };
    let narrows = if context.cmd == "kill" {
        format!(" (--by {name} only narrows other targets)")
    } else {
        String::new()
    };
    format!("a name is a target: proc {} {name}{narrows}", context.cmd)
}

/// `kill --all node`: a name already matches every process of that name
fn all_is_a_name(context: &Context) -> String {
    let Some(name) = name_around(context).map(shell_word) else {
        return String::new();
    };
    format!(
        "a name already matches every process named {name}: proc kill {name} --dry-run lists them"
    )
}

/// `kill -f node`, `by -f node`: pkill -f and pgrep -f match the command line.
/// Another flag (a signal, `-u root`) means the line is not only that, so no tip
fn whole_command_line(context: &Context) -> String {
    if has_other_flag(context, &["--cmd", "-y", "--yes", "-v", "--verbose"]) {
        return String::new();
    }
    let Some(name) = name_around(context).map(shell_word) else {
        return String::new();
    };
    let tool = if context.cmd == "by" {
        "pgrep"
    } else {
        "pkill"
    };
    let given = if context.has("--cmd") {
        ", which you gave too"
    } else {
        " in proc"
    };
    format!(
        "matching the whole command line ({tool} -f) is --cmd{given}: proc {} {name} --cmd",
        context.cmd
    )
}

/// A name a Windows line gives to a tool, as proc can take it: one plain word,
/// `.exe` and all. A number is a PID to proc, a wildcard or a comma list is
/// never "every process" (R1, R4), and a path or a switch is no name
fn windows_name(word: &str) -> Option<&str> {
    let plain = shape_of(word) == Shape::Name
        && !is_a_path(word)
        && !word.starts_with('-')
        && !word.contains(['*', '?', ',']);
    plain.then_some(word)
}

/// A PID a Windows line gives to a tool: digits only, as proc takes it
fn windows_pid(word: &str) -> Option<&str> {
    matches!(shape_of(word), Shape::Number | Shape::BigNumber).then_some(word)
}

/// `taskkill /PID 1234 /F`, `taskkill /IM node.exe /T`: only the switches on
/// tldr's page (`/pid`, `/im`, `/f`, `/t`, in any case) are read. `/F` is the
/// difference between asking the program to close (`proc stop`) and forcing it
/// (`proc kill`); `/T` is children, which `proc tree` shows. Any other switch,
/// a wildcard or no target gives no tip
fn taskkill(context: &Context) -> String {
    let mut targets: Vec<String> = Vec::new();
    let mut only_pids = true;
    let (mut force, mut tree) = (false, false);
    let mut args = context.args.iter().filter(|arg| !is_proc_flag(arg));
    while let Some(arg) = args.next() {
        if arg.eq_ignore_ascii_case("/f") {
            force = true;
        } else if arg.eq_ignore_ascii_case("/t") {
            tree = true;
        } else if arg.eq_ignore_ascii_case("/pid") {
            let Some(pid) = args.next().and_then(|value| windows_pid(value)) else {
                return String::new();
            };
            targets.push(pid.to_string());
        } else if arg.eq_ignore_ascii_case("/im") {
            let Some(name) = args.next().and_then(|value| windows_name(value)) else {
                return String::new();
            };
            only_pids = false;
            targets.push(shell_word(name));
        } else {
            return String::new();
        }
    }
    if targets.is_empty() {
        return String::new();
    }
    let said = targets.join(" ");
    match (tree, force) {
        (true, _) => {
            let (verb, does) = if force {
                ("kill", "kills")
            } else {
                ("stop", "stops")
            };
            let subject = if only_pids {
                format!("PID {said}")
            } else {
                said.clone()
            };
            format!("proc {verb} {said} {does} {subject} only, not its children; to see them: proc tree {said}")
        }
        (false, true) => format!(
            "taskkill /F is proc kill: proc kill {said} (proc asks first; --yes skips the question)"
        ),
        (false, false) => format!(
            "without /F, taskkill asks the program to close, like proc stop: proc stop {said} (proc kill {said} forces)"
        ),
    }
}

/// `tasklist`, `tasklist /FO CSV`: every process. Only `/fo` is read (tldr's
/// page); CSV is data, which is `--json` to proc, and TABLE and LIST are what
/// `proc list` already prints. Any other switch or format gives no tip
fn tasklist(context: &Context) -> String {
    let args: Vec<&String> = context
        .args
        .iter()
        .filter(|arg| !is_proc_flag(arg))
        .collect();
    match args.as_slice() {
        [] => "every process: proc list".to_string(),
        [switch, format] if switch.eq_ignore_ascii_case("/fo") => {
            if format.eq_ignore_ascii_case("csv") {
                "every process as data: proc list --json (JSON, not CSV)".to_string()
            } else if format.eq_ignore_ascii_case("table") || format.eq_ignore_ascii_case("list") {
                "every process: proc list".to_string()
            } else {
                String::new()
            }
        }
        _ => String::new(),
    }
}

/// `Stop-Process -Name node -Force`, `Stop-Process 1234`: KILL, which is `proc
/// kill`. The parameters of Microsoft's examples are read: `-Name`, `-Id` and a
/// bare number (PowerShell's position 0 is `-Id`) name the target; `-Force`,
/// `-Confirm` and `-PassThru` add nothing. Any other parameter, a bare name, a
/// comma list or a wildcard gives no tip
fn stop_process(context: &Context) -> String {
    let mut targets: Vec<String> = Vec::new();
    let mut args = context.args.iter().filter(|arg| !is_proc_flag(arg));
    while let Some(arg) = args.next() {
        if arg.eq_ignore_ascii_case("-name") {
            let Some(name) = args.next().and_then(|value| windows_name(value)) else {
                return String::new();
            };
            targets.push(shell_word(name));
        } else if arg.eq_ignore_ascii_case("-id") {
            let Some(pid) = args.next().and_then(|value| windows_pid(value)) else {
                return String::new();
            };
            targets.push(pid.to_string());
        } else if let Some(pid) = windows_pid(arg) {
            targets.push(pid.to_string());
        } else if !["-force", "-confirm", "-passthru"]
            .iter()
            .any(|known| arg.eq_ignore_ascii_case(known))
        {
            return String::new();
        }
    }
    if targets.is_empty() {
        return String::new();
    }
    let said = targets.join(" ");
    format!(
        "Stop-Process is KILL, like proc kill: proc kill {said} (proc asks first; --yes skips the question)"
    )
}

/// `Get-Process`, `Get-Process -Name node`, `Get-Process -Id 1234`,
/// `Get-Process -IncludeUserName`: what it lists, and never an acting verb. A
/// bare word is `-Name`, PowerShell's position 0. `proc` always shows the user.
/// Any other parameter, a wildcard, a number as a name or two readings give no
/// tip
fn get_process(context: &Context) -> String {
    let (mut name, mut id, mut user) = (None, None, false);
    let mut args = context.args.iter().filter(|arg| !is_proc_flag(arg));
    while let Some(arg) = args.next() {
        if arg.eq_ignore_ascii_case("-includeusername") {
            user = true;
        } else if arg.eq_ignore_ascii_case("-id") {
            // a repeated -Id has no single reading, as a repeated -Name has none
            if id.is_some() {
                return String::new();
            }
            id = args.next().and_then(|value| windows_pid(value));
            if id.is_none() {
                return String::new();
            }
        } else {
            let word = if arg.eq_ignore_ascii_case("-name") {
                args.next()
            } else {
                Some(arg)
            };
            match word.and_then(|word| windows_name(word)) {
                Some(word) if name.is_none() => name = Some(shell_word(word)),
                _ => return String::new(),
            }
        }
    }
    match (name, id) {
        (None, None) if user => "every process, with its user: proc list".to_string(),
        (None, None) => "every process: proc list".to_string(),
        (Some(name), None) => format!("processes named {name}: proc by {name}"),
        (None, Some(pid)) => format!("everything about PID {pid}: proc info {pid}"),
        (Some(_), Some(_)) => String::new(),
    }
}

/// `kill -Name node`, `kill -Name node -Force`, `kill -Name node -Confirm`:
/// PowerShell's `kill` is `Stop-Process`, and `-Name` is a plain target to proc.
/// `-Confirm` is the clause said when both are typed. Any other parameter gives
/// no tip
fn kill_name_parameter(context: &Context) -> String {
    let mut args = context.args.iter().filter(|arg| !is_proc_flag(arg));
    let Some(name) = args.next().and_then(|value| windows_name(value)) else {
        return String::new();
    };
    let (mut force, mut confirm) = (false, false);
    for arg in args {
        if arg.eq_ignore_ascii_case("-force") {
            force = true;
        } else if arg.eq_ignore_ascii_case("-confirm") {
            confirm = true;
        } else {
            return String::new();
        }
    }
    let clause = if confirm {
        "; proc kill asks before it kills anything"
    } else if force {
        "; proc kill always forces"
    } else {
        ""
    };
    format!("a name is a target: proc kill {}{clause}", shell_word(name))
}

/// `kill -Id 1234`: PowerShell's `kill` is `Stop-Process`, and `-Id` is the
/// number itself to proc. `-Force`, `-Confirm` and `-PassThru` add nothing; any
/// other parameter gives no tip
fn kill_id_parameter(context: &Context) -> String {
    let mut args = context.args.iter().filter(|arg| !is_proc_flag(arg));
    let Some(pid) = args.next().and_then(|value| windows_pid(value)) else {
        return String::new();
    };
    let known = |arg: &String| {
        ["-force", "-confirm", "-passthru"]
            .iter()
            .any(|name| arg.eq_ignore_ascii_case(name))
    };
    if args.all(known) {
        format!("a PID is a target, the number itself: proc kill {pid}")
    } else {
        String::new()
    }
}

/// `list -Id 1234`, `ps -Id 1234`: `-Id` is a PID, a target to `proc info`. Any
/// other parameter gives no tip
fn list_id_parameter(context: &Context) -> String {
    let args: Vec<&String> = context
        .args
        .iter()
        .filter(|arg| !is_proc_flag(arg))
        .collect();
    match args.as_slice() {
        [pid] => windows_pid(pid).map_or_else(String::new, |pid| {
            format!("a PID is a target: proc info {pid}")
        }),
        _ => String::new(),
    }
}

/// `list -Name node`, `ps -Name node`: PowerShell's `ps` is `Get-Process`, and
/// `-Name` is a plain target to proc. It says `proc list` for `ps` too. Any
/// other parameter gives no tip
fn list_name_parameter(context: &Context) -> String {
    let args: Vec<&String> = context
        .args
        .iter()
        .filter(|arg| !is_proc_flag(arg))
        .collect();
    match args.as_slice() {
        [name] => windows_name(name).map_or_else(String::new, |name| {
            format!("a name is a target: proc list {}", shell_word(name))
        }),
        _ => String::new(),
    }
}

/// What proc does for a signal another tool was told to send: the one signal
/// table of `kill`, `killall` and `pkill`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SignalReading {
    /// KILL, signal 9: `proc kill`
    Kill,
    /// TERM, signal 15: `proc stop`
    Term,
    /// STOP: `proc freeze`
    Stop,
    /// CONT: `proc thaw`
    Cont,
}

/// The signal a token names, with or without the leading `-`, with or without
/// `SIG`, in any case (`-9`, `-SIGSTOP`, `term`, `15`). Any other signal
/// (`HUP`, `1`, `USR1`) is `None`: proc has no spelling for it, so no tip
pub(crate) fn signal_reading(token: &str) -> Option<SignalReading> {
    let word = token.strip_prefix('-').unwrap_or(token);
    let upper = word.to_uppercase();
    match upper.strip_prefix("SIG").unwrap_or(&upper) {
        "KILL" | "9" => Some(SignalReading::Kill),
        "TERM" | "15" => Some(SignalReading::Term),
        "STOP" => Some(SignalReading::Stop),
        "CONT" => Some(SignalReading::Cont),
        _ => None,
    }
}

/// What `proc freeze` and `proc thaw` are for the targets a signal was sent to:
/// STOP is freeze
fn freeze_says(targets: &str) -> String {
    format!("pausing is freeze: proc freeze {targets} (proc thaw {targets} resumes)")
}

/// CONT is thaw
fn thaw_says(targets: &str) -> String {
    format!("resuming is thaw: proc thaw {targets}")
}

/// The flags of `kill` that change nothing about what a signal flag meant:
/// the answer and the detail of the output. Any other flag a signal row finds
/// (a second signal, `-u root`, `-f`) leaves the line without a tip, since the
/// words it would read as targets may be its values
const KILL_ANSWER_FLAGS: &[&str] = &["-y", "--yes", "-v", "--verbose"];

/// `kill -STOP 1234`, `kill -SIGSTOP 1234`: the flag is the signal
fn kill_stop(context: &Context) -> String {
    let targets = words_around(context, 0);
    if targets.is_empty() || has_other_flag(context, KILL_ANSWER_FLAGS) {
        return String::new();
    }
    freeze_says(&targets)
}

/// `kill -CONT 1234`, `kill -SIGCONT 1234`: the flag is the signal
fn kill_cont(context: &Context) -> String {
    let targets = words_around(context, 0);
    if targets.is_empty() || has_other_flag(context, KILL_ANSWER_FLAGS) {
        return String::new();
    }
    thaw_says(&targets)
}

/// `kill -KILL node`, `kill -SIGKILL node`
fn kill_signal_name(context: &Context) -> String {
    let targets = words_around(context, 0);
    if targets.is_empty() || has_other_flag(context, KILL_ANSWER_FLAGS) {
        return String::new();
    }
    format!("proc kill always sends KILL: proc kill {targets}")
}

/// `kill -s KILL node`, `kill -s 9 node`: the first word after `-s` is the
/// signal, and the signal table says what proc does for it: KILL is `proc
/// kill`, TERM the refusal of `--signal TERM`, STOP and CONT are `freeze` and
/// `thaw`, and any other signal gets no tip
fn kill_s(context: &Context) -> String {
    let targets = words_around(context, 1);
    if targets.is_empty() || has_other_flag(context, KILL_ANSWER_FLAGS) {
        return String::new();
    }
    // the word after `-s` is the signal itself: a flag there is no signal
    let Some(value) = context.args.first().filter(|value| !value.starts_with('-')) else {
        return String::new();
    };
    match signal_reading(value) {
        Some(SignalReading::Kill) => format!(
            "--signal takes only KILL, and proc kill always sends KILL: proc kill {targets}"
        ),
        Some(SignalReading::Term) => {
            let words: Vec<String> = context
                .before
                .iter()
                .chain(context.args.iter().skip(1))
                .filter(|arg| !arg.starts_with('-'))
                .cloned()
                .collect();
            signal_refusal(value, &words)
        }
        Some(SignalReading::Stop) => freeze_says(&targets),
        Some(SignalReading::Cont) => thaw_says(&targets),
        None => String::new(),
    }
}

/// `kill --force node`
fn kill_force(context: &Context) -> String {
    let targets = words_around(context, 0);
    if targets.is_empty() || has_other_flag(context, KILL_ANSWER_FLAGS) {
        return String::new();
    }
    format!("proc kill always forces (KILL): proc kill {targets}")
}

/// `kill -9 node`: the flag names what `proc kill` sends anyway
fn kill_9(_: &Context) -> String {
    "proc kill always sends KILL (signal 9); -9 changes nothing".to_string()
}

/// `kill --signal 9 node`, `kill --signal KILL node`: the value is as typed
fn kill_signal(context: &Context) -> String {
    let value = context.args.first().map_or("", String::as_str);
    if value == "9" {
        "signal 9 is KILL, which proc kill always sends".to_string()
    } else {
        format!("proc kill always sends KILL; --signal {value} changes nothing")
    }
}

/// `stop --signal 9 node`: a signal number every Unix shares is taken, and the
/// note names the signal; a name needs no note
fn stop_signal(context: &Context) -> String {
    let value = context.args.first().map_or("", String::as_str);
    shared_signal_name(value).map_or_else(String::new, |name| {
        format!("signal {value} is {name}; proc writes it --signal {name}")
    })
}

/// What a spelling that runs says it did, for the flag typed after the command
/// and the words after it (`kill -9` has none; `kill --signal 9` has the `9`)
pub fn works_note(cmd: &str, flag: &str, after: &[String]) -> String {
    let context = Context {
        args: after,
        before: &[],
        cmd,
    };
    GUESSES
        .iter()
        .find(|guess| {
            guess.answer == Answer::Works
                && matches!(guess.typed, Typed::Flag { cmd: name, flag: typed } if name == cmd && typed == flag)
        })
        .map_or_else(String::new, |row| (row.says)(&context))
}

/// Whether the value of `kill --signal` names KILL, the one signal `proc kill`
/// sends: `KILL` or `SIGKILL` in any case, or `9`
pub fn names_kill(value: &str) -> bool {
    signal_word(value) == "KILL" || value == "9"
}

/// A signal's name as `stop --signal` reads it: upper case, without a `SIG`
fn signal_word(value: &str) -> String {
    let upper = value.to_uppercase();
    upper.strip_prefix("SIG").unwrap_or(&upper).to_string()
}

/// Why `kill --signal` refuses a signal that is not KILL, and what to type for
/// it: the value and the targets as the person typed them, read through the one
/// signal table. TERM is `stop` (or `kill --graceful`), STOP is `freeze` and
/// CONT is `thaw`, as `kill -s` says. Any other signal gets the fact alone: `proc
/// kill` sends KILL. `stop -S` is not named for it, since `stop` sends KILL to
/// what outlives its timeout, and a process that was to reload or pause is
/// still there
pub fn signal_refusal(value: &str, targets: &[String]) -> String {
    let targets = targets
        .iter()
        .map(|target| shell_word(target))
        .collect::<Vec<_>>()
        .join(" ");
    let fact = "proc kill always sends KILL";
    // a value that starts with `-` is no signal name here
    let reading = signal_reading(value).filter(|_| !value.starts_with('-'));
    match reading {
        Some(SignalReading::Term) => format!(
            "{fact}; {} is proc stop {targets} (or proc kill {targets} --graceful)",
            shell_word(value)
        ),
        Some(SignalReading::Stop) if !targets.is_empty() => {
            format!("{fact}; {}", freeze_says(&targets))
        }
        Some(SignalReading::Cont) if !targets.is_empty() => {
            format!("{fact}; {}", thaw_says(&targets))
        }
        _ => fact.to_string(),
    }
}

/// The seconds `stop` waits before KILL, as its own definition says
fn stop_timeout() -> String {
    Cli::command()
        .find_subcommand("stop")
        .and_then(|stop| stop.get_arguments().find(|arg| arg.get_id() == "timeout"))
        .and_then(|timeout| timeout.get_default_values().first())
        .map_or_else(String::new, |value| value.to_string_lossy().into_owned())
}

/// `stop --force node`
fn stop_force(context: &Context) -> String {
    let targets = words_around(context, 0);
    if targets.is_empty() {
        return String::new();
    }
    format!(
        "stop already forces: KILL follows after --timeout ({} s); KILL now is proc kill {targets}, sooner is --timeout 2",
        stop_timeout()
    )
}

/// `stop -9 node`
fn stop_9(context: &Context) -> String {
    let targets = words_around(context, 0);
    if targets.is_empty() {
        return String::new();
    }
    format!("stop sends TERM, then KILL after --timeout; KILL now is proc kill {targets}")
}

/// `stop node -s TERM`: the signal flag is `-S`, and the word after `-s` is the signal
fn stop_s(context: &Context) -> String {
    let targets = words_around(context, 1);
    let Some(signal) = context.args.first().filter(|arg| !arg.starts_with('-')) else {
        return String::new();
    };
    if targets.is_empty() {
        return String::new();
    }
    let signal = shell_word(signal);
    format!("the signal flag is -S (--signal): proc stop {targets} -S {signal}")
}

/// `ps -ef`, `list -a`: every process is what the command lists
fn lists_everything(context: &Context) -> String {
    let like = if context.cmd == "ps" {
        ", like ps -ef"
    } else {
        ""
    };
    format!("proc {} already lists every process{like}", context.cmd)
}

/// `ps -C node`
fn ps_c(context: &Context) -> String {
    let Some(name) = name_around(context).map(shell_word) else {
        return String::new();
    };
    format!(
        "processes named {name}, like ps -C: proc {} {name}",
        context.cmd
    )
}

/// `list -f`
fn list_f(context: &Context) -> String {
    format!(
        "full command lines (ps -f): proc {} -v; matching them (pkill -f): --cmd",
        context.cmd
    )
}

/// `list --sort -cpu`
fn sort_minus_cpu(context: &Context) -> String {
    format!(
        "--sort cpu already puts the biggest first: proc {} --sort cpu",
        context.cmd
    )
}

/// `list --sort rss`
fn sort_rss(context: &Context) -> String {
    format!(
        "mem is the resident memory, ps's rss: proc {} --sort mem",
        context.cmd
    )
}

/// `list --top 5`, `list --head 5`
fn first_rows(context: &Context) -> String {
    match reading(context) {
        Some(Reading::Number(n)) => format!(
            "the first {n} rows: proc {} --limit {n} (-n {n})",
            context.cmd
        ),
        _ => String::new(),
    }
}

/// `list --tree`
fn tree_flag(_context: &Context) -> String {
    "the process tree: proc tree".to_string()
}

/// `top -o cpu`
fn top_o_cpu(_context: &Context) -> String {
    "sorted by CPU: proc watch --sort cpu".to_string()
}

/// `top -o mem`: macOS's sort by memory. `-o` takes `cpu` and `mem` here; any
/// other value (`rsize`, `+cpu`) is no row
fn top_o_mem(_context: &Context) -> String {
    "sorted by memory: proc watch --sort mem".to_string()
}

/// `ps -r`: macOS's sort by CPU
fn ps_r(context: &Context) -> String {
    format!("by CPU, biggest first: proc {} --sort cpu", context.cmd)
}

/// `ps -m`: macOS's sort by memory
fn ps_m(context: &Context) -> String {
    format!("by memory, biggest first: proc {} --sort mem", context.cmd)
}

/// `ps -o ppid= -p 1234`: the parent of a PID. The PID is the value of `-p`; a
/// line without one, or with anything else around it, gets no tip
fn ps_o_ppid(context: &Context) -> String {
    let args: Vec<&String> = context
        .args
        .iter()
        .filter(|arg| !is_proc_flag(arg))
        .collect();
    let [flag, pid] = args.as_slice() else {
        return String::new();
    };
    if *flag != "-p" || shape_of(pid) != Shape::Number || !context.before.is_empty() {
        return String::new();
    }
    format!("the parent of PID {pid}: proc info {pid} (the whole chain: proc why {pid})")
}

/// A port number from 1 to 65535, as written (`3000`, no sign, no spaces)
fn port_number(word: &str) -> Option<u16> {
    let plain = !word.is_empty() && word.bytes().all(|b| b.is_ascii_digit());
    word.parse::<u16>().ok().filter(|port| plain && *port > 0)
}

/// The port a word names, in any of the forms [`Shape::Port`] and
/// [`Shape::PortForm`] cover
fn port_of(word: &str) -> Option<u16> {
    if let Some(port) = word.strip_prefix(':') {
        return port_number(port);
    }
    if let Some((port, protocol)) = word.split_once('/') {
        return port_number(port).filter(|_| matches!(protocol, "tcp" | "udp"));
    }
    let (host, port) = word.rsplit_once(':')?;
    if host.is_empty() || host.contains(char::is_whitespace) {
        return None;
    }
    port_number(port)
}

/// What a word looks like as a target
pub fn shape_of(word: &str) -> Shape {
    if word.starts_with(':') {
        return if port_of(word).is_some() {
            Shape::Port
        } else {
            Shape::Name
        };
    }
    if !word.is_empty() && word.bytes().all(|b| b.is_ascii_digit()) {
        return match word.parse::<u64>() {
            Ok(0) => Shape::Name,
            Ok(n) if n <= 65535 => Shape::Number,
            _ => Shape::BigNumber,
        };
    }
    if port_of(word).is_some() {
        return Shape::PortForm;
    }
    match word.split_once('-') {
        Some((from, to)) if port_number(from).is_some() && port_number(to).is_some() => {
            Shape::PortRange
        }
        _ => Shape::Name,
    }
}

/// The port a word spells as another tool would: `3000` (no `:`), `3000/tcp`,
/// `3000/udp`, `tcp:3000`, `localhost:3000`, `127.0.0.1:3000`, `[::1]:3000`.
/// `:3000`, which proc reads as the port it is, spells nothing else, and a
/// number outside 1 to 65535 or a range names no port
pub fn port_spelling(word: &str) -> Option<u16> {
    if word.starts_with(':') {
        return None;
    }
    port_number(word).or_else(|| port_of(word))
}

/// What the table of listening ports says about one port
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Holders {
    /// Who listens on it: each holder's name and PID, PID ascending
    Held(Vec<(String, u32)>),
    /// Nobody does, as far as proc can tell
    Empty,
    /// Something may, and proc can't see it (another user's process, or a
    /// system that hides other users' sockets)
    Unseen(UnseenPort),
    /// The table could not be read
    Unreadable,
}

/// Where a [`PortReading`] gets the table of listening ports from
type Loader = Box<dyn FnOnce() -> Result<Vec<PortInfo>>>;

/// How a [`PortReading`] tells why a port with no holder may be in use all the
/// same (see [`PortInfo::unseen_reader`])
type Unseener = Box<dyn FnMut(u16) -> Option<Unseen>>;

/// The table of listening ports, for the hints of one command: read when a
/// hint first needs it, and at most once however many targets ask. A reading
/// that failed is not tried again, so a hint then has the spelling alone.
pub struct PortReading {
    /// What reads the table, until it is used
    load: Option<Loader>,
    /// The table, once read; `None` when it could not be
    table: Option<Vec<PortInfo>>,
    /// Why a port with no holder may be in use all the same. It reads the
    /// system's table of every socket once, for every port asked
    unseen: Unseener,
    /// How many times the table was read
    reads: usize,
}

impl PortReading {
    fn from(load: Loader, unseen: Unseener) -> Self {
        PortReading {
            load: Some(load),
            table: None,
            unseen,
            reads: 0,
        }
    }

    /// A reading of this machine's table, made when a hint first asks for it
    pub fn lazy() -> Self {
        Self::from(
            Box::new(PortInfo::get_all_listening),
            Box::new(PortInfo::unseen_reader()),
        )
    }

    /// A reading of a table a command read already (`SocketReading::ports`),
    /// so its hints cost no second read
    pub fn of(listening: Vec<PortInfo>) -> Self {
        Self::with(listening, PortInfo::unseen_reader())
    }

    /// [`PortReading::of`], with the answer to "is the port in use by a
    /// process proc can't see" given, so a test does not ask the machine
    pub(crate) fn with(
        listening: Vec<PortInfo>,
        unseen: impl FnMut(u16) -> Option<Unseen> + 'static,
    ) -> Self {
        Self::from(Box::new(move || Ok(listening)), Box::new(unseen))
    }

    /// A reading whose table can't be read, for a test
    pub fn failing() -> Self {
        Self::from(
            Box::new(|| Err(ProcError::SystemError("no port table".to_string()))),
            Box::new(|_| None),
        )
    }

    /// What the table says about `port`: who holds it, that nobody does, that
    /// proc can't see its holder (see `crate::core::port::visible_holders`),
    /// or that the table could not be read
    pub fn holders(&mut self, port: u16) -> Holders {
        let Some(held) = self.held(port) else {
            return Holders::Unreadable;
        };
        if held.is_empty() {
            return match (self.unseen)(port) {
                Some(why) => Holders::Unseen(UnseenPort { port, why }),
                None => Holders::Empty,
            };
        }
        Holders::Held(held)
    }

    /// Who the table says holds `port`, each holder's name and PID, PID
    /// ascending; `None` when the table could not be read. It never asks
    /// whether a process proc can't see holds the port, which takes a reading
    /// of its own
    fn held(&mut self, port: u16) -> Option<Vec<(String, u32)>> {
        if let Some(load) = self.load.take() {
            self.reads += 1;
            self.table = load().ok();
        }
        let table = self.table.as_ref()?;
        let mut held: Vec<(String, u32)> = holders_in(table.clone(), port)
            .into_iter()
            .map(|holder| (holder.process_name, holder.pid))
            .collect();
        held.sort_by_key(|(_, pid)| *pid);
        Some(held)
    }

    /// How many times the table was read: none, or one
    #[cfg(test)]
    pub(crate) fn reads(&self) -> usize {
        self.reads
    }
}

/// What the table says about a port a target spelled, said after the typed
/// word: `port 3000 is :3000, held by node (PID 4242): proc on :3000`.
/// `everywhere` says the spelling named a host, which no `:3000` has
fn port_facts(port: u16, everywhere: bool, holders: Holders) -> String {
    let address = if everywhere { ", on every address" } else { "" };
    match holders {
        Holders::Held(held) => {
            let held: Vec<String> = held
                .iter()
                .map(|(name, pid)| format!("{} (PID {pid})", escape_control(name)))
                .collect();
            format!(
                "port {port} is :{port}{address}, held by {}: proc on :{port}",
                held.join(", ")
            )
        }
        Holders::Empty => {
            format!("port {port} would be :{port}{address}, and nothing listens on it either")
        }
        Holders::Unseen(unseen) => match unseen.why {
            Unseen::OtherUser => format!(
                "port {port} is :{port}{address}, in use by a process proc can't see (see proc on :{port})"
            ),
            Unseen::Hidden(_) => format!("port {port} is :{port}{address}; {unseen}"),
        },
        Holders::Unreadable => format!("port {port} is :{port}{address}"),
    }
}

/// The hint for a target that matched nothing, or `None` when it has none:
/// what a number or a port spelled as another tool does would be as a port to
/// proc, and who holds that port. It reads the port table through `ports`,
/// once for every target of the command, and never for a word that names no
/// port. It says what proc reads the word as and what the table holds, and
/// never runs the other reading.
pub fn target_hint(target: &str, ports: &mut PortReading) -> Option<String> {
    match shape_of(target) {
        Shape::Number | Shape::PortForm => {
            let port = port_spelling(target)?;
            let head = if shape_of(target) == Shape::Number {
                format!("{target} is a PID to proc")
            } else {
                format!("'{}' is a name to proc", escape_control(target))
            };
            let named_host = shape_of(target) == Shape::PortForm
                && !target.contains('/')
                && !target.starts_with("tcp:")
                && !target.starts_with("udp:");
            let facts = port_facts(port, named_host, ports.holders(port));
            let caveat = tcp_only(&Context::after(&[target.to_string()]));
            Some(format!("{head}; {facts}{caveat}"))
        }
        Shape::PortRange => {
            let (from, to) = port_range(target)?;
            Some(format!(
                "'{target}' is a name to proc; ports go one by one (:{from} :{} ...), and proc ports --range {from}-{to} lists what holds them",
                from + 1
            ))
        }
        Shape::Port => {
            let port = port_number(target.strip_prefix(':')?)?;
            (ports.holders(port) == Holders::Empty).then(|| nothing_listens(port))
        }
        Shape::BigNumber | Shape::Name => None,
    }
}

/// The ports a range spells, `3000-3005`, when it runs up from one port to a
/// later one. A range that runs backwards, or from a port to itself, names
/// no ports to go one by one through, and `proc ports --range` refuses the
/// first: no line for either, since `:3000 :3001 ...` would be untrue of them
fn port_range(word: &str) -> Option<(u16, u16)> {
    let (from, to) = word.split_once('-')?;
    let (from, to) = (port_number(from)?, port_number(to)?);
    (from < to).then_some((from, to))
}

/// The hint for a port nothing listens on
fn nothing_listens(port: u16) -> String {
    format!("nothing listens on port {port}")
}

/// [`target_hint`] for each of `targets`, the ones that have one, in order,
/// from one reading
pub fn target_hints(targets: &[String], ports: &mut PortReading) -> Vec<String> {
    targets
        .iter()
        .filter_map(|target| target_hint(target, ports))
        .collect()
}

/// The note for a number that has two live readings: `typed`, a bare number
/// from 1 to 65535, found `process` as the PID it is, and another process
/// holds the port of that number. `5000 is PID 5000 (node); port 5000 is
/// :5000, held by ControlCenter (PID 671): proc on :5000`, naming only the
/// holders other than the process. proc acts on the PID, as always; the note
/// says what the port is, and never runs that reading. `None` when the number is no port, found another PID, or its port
/// has no holder but the process (or none proc can see), and when the table
/// can't be read: the note is never an error.
pub fn both_readings(typed: &str, process: &Process, ports: &mut PortReading) -> Option<String> {
    let port = port_number(typed).filter(|port| u32::from(*port) == process.pid)?;
    // the note is about the other holders: the process itself is the PID reading
    let others: Vec<(String, u32)> = ports
        .held(port)?
        .into_iter()
        .filter(|(_, pid)| *pid != process.pid)
        .collect();
    (!others.is_empty()).then(|| {
        let facts = port_facts(port, false, Holders::Held(others));
        let name = escape_control(&process.name);
        format!("{typed} is PID {} ({name}); {facts}", process.pid)
    })
}

/// [`both_readings`] for each of `targets` that is a bare number and found its
/// own PID among `processes`, in order, from one reading of the table. A name,
/// a port, or a number that found nothing reads no table
pub fn reading_notes(
    targets: &[String],
    processes: &[Process],
    ports: &mut PortReading,
) -> Vec<String> {
    targets
        .iter()
        .filter_map(|typed| {
            let found = |p: &&Process| port_number(typed).is_some_and(|n| u32::from(n) == p.pid);
            both_readings(typed, processes.iter().find(found)?, ports)
        })
        .collect()
}

/// The `InvalidInput` text of `proc free` for `targets`, the first of which
/// that is not written `:3000` is the one it refuses. `free` takes ports
/// only, so it can say exactly what to write: a number or a port spelled as
/// another tool does is the port `:3000` (a number is a PID to proc, and
/// `proc kill` takes it), several of them are each a port, and a range is
/// each of its ports, one by one. A name, `all`, or what has no reading as a
/// port keeps the refusal it always had
pub fn free_takes_ports(targets: &[String]) -> String {
    let refused = targets
        .iter()
        .find(|target| shape_of(target) != Shape::Port)
        .map_or("", String::as_str);
    // every target as a port, when each is one or spells one
    let ports: Option<Vec<u16>> = targets
        .iter()
        .map(|target| port_spelling(target).or_else(|| port_of(target)))
        .collect();
    match (shape_of(refused), ports, port_range(refused)) {
        (Shape::Number | Shape::PortForm, Some(ports), _) if ports.len() > 1 => {
            let port = port_spelling(refused).unwrap_or_default();
            let each: Vec<String> = ports.iter().map(|port| format!(":{port}")).collect();
            format!(
                "proc free takes ports, written :{port}: proc free {}",
                each.join(" ")
            )
        }
        (Shape::Number, Some(ports), _) => format!(
            "proc free takes ports, written :{0}: proc free :{0} (got '{refused}'; PID {refused} is proc kill {refused})",
            ports[0]
        ),
        (Shape::PortForm, Some(ports), _) => format!(
            "proc free takes ports, written :{0}: proc free :{0} (got '{1}')",
            ports[0],
            escape_control(refused)
        ),
        (Shape::PortRange, _, Some((from, to))) => format!(
            "proc free takes each port: proc free :{from} :{} ... (got '{refused}'); proc ports --range {from}-{to} shows what holds them",
            from + 1
        ),
        _ => format!(
            "proc free only works with port targets (e.g. :3000), got '{}'. Use proc kill for processes.",
            escape_control(refused)
        ),
    }
}

/// What `proc by` says when it got a second name (`proc by uv python`): `by`
/// takes one name and `list` takes several. `args` is the line after the
/// program name and `unexpected` the word clap refused. The tip is the same
/// line with `list` for the command, and only when `list` reads that line, so
/// every flag in it means what it meant to `by`. A refused flag (`--nme`) is
/// not a name and gets `None`
pub fn several_names(args: &[String], unexpected: &str) -> Option<String> {
    if unexpected.starts_with('-') {
        return None;
    }
    let at = args.iter().position(|arg| !arg.starts_with('-'))?;
    let mut line = args.to_vec();
    line[at] = "list".to_string();
    let program = std::iter::once("proc".to_string());
    Cli::command()
        .try_get_matches_from(program.chain(line.iter().cloned()))
        .is_ok()
        .then(|| {
            let words: Vec<String> = line.iter().map(|word| shell_word(word)).collect();
            format!(
                "by takes one name; list takes several: proc {}",
                words.join(" ")
            )
        })
}

/// The hint for a target whose lookup failed with `error`. A port with no
/// holder was found empty by the lookup that failed, so it needs no second
/// read; a port proc can't see the holder of, a name left out because proc
/// runs under it, and a holder that ended between two lookups are each said
/// already by what proc prints for them, and get none.
pub fn miss_hint(target: &str, error: &ProcError, ports: &mut PortReading) -> Option<String> {
    match error {
        ProcError::PortNotFound(port) => Some(nothing_listens(*port)),
        ProcError::PortUnseen(_) | ProcError::AncestorsOnly { .. } | ProcError::ProcessGone(_) => {
            None
        }
        _ => target_hint(target, ports),
    }
}

/// The word the person typed for the command: the first argument that is no
/// flag (`ps`, `list`, `l`), before clap resolves an alias to the command's
/// name. With no such word it is `proc`, the program itself
pub fn typed_verb(args: &[String]) -> String {
    args.iter()
        .find(|arg| !arg.starts_with('-'))
        .cloned()
        .unwrap_or_else(|| "proc".to_string())
}

/// What a name that matched nothing was probably meant as: a spelling of `ps`
/// (`aux`, `ax`), read as a name. `command` is the word typed (`ps`, `list`,
/// `l`) or `by`. It is `None` for any other name: no tip beats a wrong tip.
/// Only said when the name found nothing, never when it found a process
pub fn name_hint(name: &str, command: &str) -> Option<String> {
    let args = [name.to_string()];
    let context = Context {
        args: &args,
        before: &[],
        cmd: command,
    };
    GUESSES
        .iter()
        .find(|guess| matches!(guess.typed, Typed::Name(row) if row == name))
        .map(|row| (row.says)(&context))
}

/// What a value given to a flag was probably meant as: `list -p 3000` is
/// `lsof -p 3000` to someone who knows it, and `-p` is `--path` here. It says
/// so when the value is a number and no such path exists, and is `None` for
/// everything else, a number that is a path included
pub fn value_note(cmd: &str, flag: &str, value: &str) -> Option<String> {
    let is_number = !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit());
    if !matches!(cmd, "list" | "ps") || flag != "-p" || !is_number || Path::new(value).exists() {
        return None;
    }
    Some(format!(
        "-p is --path, an executable path; PID {value} is proc info {value}"
    ))
}

/// Where a short flag was typed: the index of the word that holds it and what
/// follows the flag in that word (`-vn2` holds `n` with `2` after it).
///
/// Only words before a `--` count, and a long flag is not a short one. Scanning
/// a cluster stops at the first short flag that takes a value, because
/// everything after it is that flag's value (`-tn` is `--timeout n`); the flag
/// asked for is checked first, so it counts even where another command's flag of
/// the same letter takes a value. The same letters as `is_json_flag` in
/// `main.rs`, which reads clusters the same way.
fn find_short(args: &[String], flag: char) -> Option<(usize, &str)> {
    args.iter()
        .take_while(|arg| *arg != "--")
        .enumerate()
        .find_map(|(index, arg)| {
            let cluster = arg.strip_prefix('-').filter(|c| !c.starts_with('-'))?;
            for (at, c) in cluster.char_indices() {
                if c == flag {
                    return Some((index, &cluster[at + c.len_utf8()..]));
                }
                if matches!(c, 'b' | 'd' | 'i' | 'l' | 'n' | 'p' | 'r' | 's' | 'S' | 't') {
                    return None;
                }
            }
            None
        })
}

/// Whether the short flag `flag`, one that takes no value, was typed: `-l`,
/// `-el`, but not `--local`, not after `--`, and not as the value of a flag
/// earlier in its cluster
pub fn short_given(args: &[String], flag: char) -> bool {
    find_short(args, flag).is_some()
}

/// The value given to the short flag `flag`, or `None` if it was not typed:
/// `-n 2`, `-n2`, `-n=2` and `-vn 2` all give `2`. It is empty when nothing
/// follows the flag (a line clap would have refused)
pub fn short_value(args: &[String], flag: char) -> Option<String> {
    let (index, rest) = find_short(args, flag)?;
    Some(if rest.is_empty() {
        args.get(index + 1).cloned().unwrap_or_default()
    } else {
        rest.strip_prefix('=').unwrap_or(rest).to_string()
    })
}

/// The notes for the spellings the next major release changes, each said on a
/// line that works today, in human output only (none under `--json`, none for
/// the long spelling, none after `--`): the comma notice first, then
/// `watch`, `top` and `wait` with `-n` (`--interval` here, `--limit` in `list`
/// and in the next major release), `watch` and `top` with `-l` (`--limit`
/// here, which the next major release gives to `-n`), `ports -l` (`--local`
/// here) and `list -p`, `ps -p` (`--path` here). The notes of one command come
/// in the order the flags were typed. `args` is the line the matches were
/// parsed from
pub fn deprecation_notices(matches: &clap::ArgMatches, args: &[String]) -> Vec<String> {
    let mut notices: Vec<String> = comma_notice(matches).into_iter().collect();
    let Some((command, sub)) = matches.subcommand() else {
        return notices;
    };
    // the commands with a spelling that changes, all of which take `--json`
    if !matches!(command, "watch" | "wait" | "ports" | "list") || sub.get_flag("json") {
        return notices;
    }
    match command {
        "watch" | "wait" => {
            // one note per flag, in the order typed; `-l` is `watch`'s alone,
            // since `wait` has no `-l`
            let mut typed: Vec<(usize, String)> = Vec::new();
            if let (Some((at, _)), Some(value)) = (find_short(args, 'n'), short_value(args, 'n')) {
                typed.push((
                    at,
                    format!(
                        "-n is --interval here; it becomes --limit in the next major release, \
                     as in list: write --interval {value}"
                    ),
                ));
            }
            if let (Some((at, _)), Some(value)) = (
                find_short(args, 'l').filter(|_| command == "watch"),
                short_value(args, 'l'),
            ) {
                typed.push((
                    at,
                    format!(
                        "-l is --limit here; the next major release stops using -l for it: \
                         write --limit {value}"
                    ),
                ));
            }
            typed.sort_by_key(|(at, _)| *at);
            notices.extend(typed.into_iter().map(|(_, note)| note));
        }
        "ports" => {
            if short_given(args, 'l') {
                notices.push(
                    "-l is --local here; the next major release stops using -l for it: \
                     write --local"
                        .to_string(),
                );
            }
        }
        // `list`, which `ps` is the other name of
        _ => {
            // one note per mistake: where `value_note` says `-p 3000` is a
            // path and not a PID, it speaks alone
            let pid_note = short_value(args, 'p')
                .is_some_and(|value| value_note("list", "-p", &value).is_some());
            if short_given(args, 'p') && !pid_note {
                notices.push(
                    "-p is --path (an executable path) here; the next major release stops \
                     using -p for it, and a --path that does not exist will exit 4, as --in \
                     does: write --path"
                        .to_string(),
                );
            }
        }
    }
    notices
}

/// Edit distance between two words: single-character insertions, deletions
/// and substitutions
pub fn edit_distance(a: &str, b: &str) -> usize {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let (m, n) = (a.len(), b.len());
    let mut dp = vec![vec![0usize; n + 1]; m + 1];
    for (i, row) in dp.iter_mut().enumerate().take(m + 1) {
        row[0] = i;
    }
    for (j, val) in dp[0].iter_mut().enumerate().take(n + 1) {
        *val = j;
    }
    for i in 1..=m {
        for j in 1..=n {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            dp[i][j] = (dp[i - 1][j] + 1)
                .min(dp[i][j - 1] + 1)
                .min(dp[i - 1][j - 1] + cost);
        }
    }
    dp[m][n]
}

/// Whether one word holds the other, with at least three letters in common
fn holds_the_other(a: &str, b: &str) -> bool {
    let (short, long) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    short.len() >= 3 && long.contains(short)
}

/// The gate for a "did you mean": the candidates that are a real typo of
/// `typed`, closest first and at most three.
///
/// A candidate stays if its edit distance is at most 1 for a word of up to four
/// letters and at most 2 for a longer one, or if one word holds the other with
/// at least three letters in common (`fre` and `free`, `memory` and `mem`,
/// `cpu` and `min-cpu`). A single letter has no spelling to be close to, so it
/// gets nothing. Leading dashes are not part of the spelling.
pub fn typo_tip(typed: &str, candidates: &[String]) -> Vec<String> {
    // commands are lowercase: a typo in the case alone is still the typo (`Port`)
    let lowered = typed.trim_start_matches('-').to_ascii_lowercase();
    let word = lowered.as_str();
    if word.len() < 2 {
        return Vec::new();
    }
    let limit = if word.len() <= 4 { 1 } else { 2 };
    let mut kept: Vec<(usize, &String)> = candidates
        .iter()
        .map(|candidate| {
            (
                edit_distance(word, candidate.trim_start_matches('-')),
                candidate,
            )
        })
        .filter(|(distance, candidate)| {
            *distance <= limit || holds_the_other(word, candidate.trim_start_matches('-'))
        })
        .collect();
    kept.sort_by_key(|(distance, _)| *distance);
    kept.into_iter()
        .take(3)
        .map(|(_, candidate)| candidate.clone())
        .collect()
}

/// The command's own `Usage:` line, as rendered from its definition: it never
/// shows a flag the user did not type. `None` for a name that is no command.
pub fn plain_usage(subcommand: &str) -> Option<String> {
    let mut command = Cli::command();
    command.build();
    let usage = command.find_subcommand_mut(subcommand)?.render_usage();
    Some(usage.to_string())
}

/// The tip for a line clap refused, from the table of guesses; `None` when the
/// table has no row for it (the distance gate speaks then).
///
/// Five lines have a row: an unknown verb (`lsof -i :3000`) or a lone bare
/// word (`proc 3000`, `proc node`), a positional the command does not take
/// (`ports 3000`), a command's alias with no target (`i`), and a flag or a
/// value clap refused (`kill --port 3000`, `ports -tlnp`, `list --sort rss`):
/// the whole raw token is matched, and a row that owns the refused token but
/// has no reading for the line answers `Some` of an empty string too. A row for
/// a flag the command accepts (`on -i`, `ports -n`) only reads the line around
/// it: with no reading it answers `None`. A claimed verb whose row has no
/// reading for the line, bare or with words it can't read, answers `Some` of an
/// empty string: the table claimed the word, so the distance gate does not run
/// (`who` is not a typo of `why`) and the caller prints no tip. The exception
/// is the typos the spec keeps (`KEPT_TYPOS`) typed alone, which answer
/// `None`: bare `port` goes to the gate and gets `did you mean 'ports'?`.
pub fn parse_error_tip(args: &[String], kind: ErrorKind, unknown: Option<&str>) -> Option<String> {
    match kind {
        ErrorKind::InvalidSubcommand => verb_tip(args, unknown?),
        ErrorKind::UnknownArgument => {
            let unknown = unknown?;
            if unknown.starts_with('-') {
                flag_tip(args, kind, Some(unknown))
            } else {
                extra_tip(args, unknown)
            }
        }
        ErrorKind::InvalidValue => flag_tip(args, kind, unknown),
        ErrorKind::MissingRequiredArgument => {
            no_target_tip(args).or_else(|| flag_tip(args, kind, None))
        }
        _ => None,
    }
}

/// [`parse_error_tip`], with the tip of a number that can be a port or a PID
/// (`proc 3000`, `who 3000`) narrowed to the reading this machine has:
/// something listens on port 3000 and no process has PID 3000, the port alone
/// (`proc on :3000`); a process has PID 3000 and nothing listens on the port,
/// the PID alone (`proc on 3000`). When both are there, neither is, or the port
/// table can't be read, the tip keeps both readings. `pid_runs` says whether a
/// process has a PID. Only such a number reads the table and asks `pid_runs`,
/// each once; any other line gets [`parse_error_tip`]'s answer and reads
/// nothing. It changes what the tip says, never what proc does (R1): a number
/// is still a PID.
pub fn parse_error_tip_here(
    args: &[String],
    kind: ErrorKind,
    unknown: Option<&str>,
    ports: &mut PortReading,
    pid_runs: impl FnOnce(u32) -> bool,
) -> Option<String> {
    let tip = parse_error_tip(args, kind, unknown)?;
    // the number the tip names both readings of, as the tip spells it
    let Some(n) = args
        .iter()
        .filter_map(|arg| arg.parse::<u16>().ok())
        .find(|n| tip == two_readings(u64::from(*n)))
    else {
        return Some(tip);
    };
    let port_in_use = match ports.holders(n) {
        Holders::Held(_) | Holders::Unseen(_) => true,
        Holders::Empty => false,
        Holders::Unreadable => return Some(tip),
    };
    let narrowed = match (port_in_use, pid_runs(u32::from(n))) {
        (true, false) => port_reading(u64::from(n)),
        (false, true) => pid_reading(u64::from(n)),
        _ => tip,
    };
    Some(narrowed)
}

/// Claimed verbs that are also a real typo of a command and keep the "did you
/// mean" when typed alone: the spec's "Kept" list (design section 4: `port` is
/// `ports`, `pstree` is `tree`). `pstree` always has a row tip, so only `port`
/// reaches the gate today
const KEPT_TYPOS: &[&str] = &["port", "pstree"];

/// An unknown verb, or a bare word that is none
fn verb_tip(args: &[String], verb: &str) -> Option<String> {
    let at = args.iter().position(|arg| arg == verb)?;
    let after = &args[at + 1..];
    // a verb matches ignoring ASCII case, as Windows commands and PowerShell
    // cmdlets do (`Stop-Process`, `stop-process`, `TASKKILL`); the table keeps
    // one lowercase spelling of each
    let row = GUESSES
        .iter()
        .find(|guess| matches!(guess.typed, Typed::Verb(name) if name.eq_ignore_ascii_case(verb)));
    if let Some(row) = row {
        let tip = (row.says)(&Context::after(after));
        if !tip.is_empty() {
            return Some(tip);
        }
        // The table claimed the verb and has no reading for the line: no tip,
        // and no distance tip either (`who am i`, bare `who`, bare `pkill`).
        // Only the typos the spec keeps fall through to the gate, typed alone
        let alone = after.iter().all(|arg| is_proc_flag(arg));
        return if alone
            && KEPT_TYPOS
                .iter()
                .any(|kept| kept.eq_ignore_ascii_case(verb))
        {
            None
        } else {
            Some(tip)
        };
    }
    // a bare word: `proc 3000`, `proc node`. Not `proc stat 1`, which has more
    // words than a target
    if after.iter().any(|arg| !arg.starts_with('-')) {
        return None;
    }
    let shape = shape_of(verb);
    let row = GUESSES
        .iter()
        .find(|guess| matches!(guess.typed, Typed::Bare(bare) if bare == shape))?;
    // a real typo of a command gets the "did you mean", not a name lookup
    if shape == Shape::Name && is_a_typo_of_a_command(verb) {
        return None;
    }
    Some((row.says)(&Context::after(&args[at..])))
}

/// Whether the word is a real typo of one of proc's commands (`kil`, `lisst`)
fn is_a_typo_of_a_command(word: &str) -> bool {
    let names: Vec<String> = Cli::command()
        .get_subcommands()
        .map(|command| command.get_name().to_string())
        .collect();
    !typo_tip(word, &names).is_empty()
}

/// A positional the command does not take: `proc ports 3000`
fn extra_tip(args: &[String], word: &str) -> Option<String> {
    let at = args.iter().position(|arg| arg == word)?;
    let verb = args[..at].iter().find(|arg| !arg.starts_with('-'))?;
    let cmd = Cli::command()
        .find_subcommand(verb)
        .map(|command| command.get_name().to_string())?;
    let shape = shape_of(word);
    let row = GUESSES.iter().find(|guess| {
        matches!(guess.typed, Typed::Extra { cmd: name, shape: kind } if name == cmd && kind == shape)
    })?;
    Some((row.says)(&Context::after(&args[at..])))
}

/// A row of the table that was typed on the line, and the tokens of the line it
/// covers
struct Hit {
    guess: &'static Guess,
    /// Where its tokens start among the ones after the command
    start: usize,
    /// Where they end: one token for a flag, two for a flag and its value
    end: usize,
    /// The value of a `--flag=value` token
    attached: Option<String>,
    /// Whether the row owns the token clap refused. A row for a flag the command
    /// accepts (`on -i`, `ports -n`) only reads the line around it, so with no
    /// reading it leaves the line to the gate
    claimed: bool,
}

/// The flag a token spells, without its `=value`
fn flag_name(token: &str) -> &str {
    token.split_once('=').map_or(token, |(flag, _)| flag)
}

/// Whether a raw token is the one clap refused as `unknown`: the flag itself, or
/// a short flag written in a cluster (`-tlnp` is `-t`, `-cpu` is `-c`)
fn spells(token: &str, unknown: &str) -> bool {
    flag_name(token) == unknown
        || (token.starts_with('-') && !token.starts_with("--") && token.get(..2) == Some(unknown))
}

/// Whether a flag is spelled as a PowerShell parameter: `-` then an uppercase
/// letter, then at least one lowercase letter (`-Id`, `-Name`, `-Force`).
/// PowerShell ignores the case of its parameters; `-KILL`, `-A` and `-ef` are
/// not of this style
fn is_powershell_style(flag: &str) -> bool {
    let mut letters = flag.strip_prefix('-').unwrap_or_default().chars();
    letters
        .next()
        .is_some_and(|first| first.is_ascii_uppercase())
        && letters
            .next()
            .is_some_and(|second| second.is_ascii_lowercase())
}

/// The row for a flag typed after a command. A row whose flag is a PowerShell
/// parameter matches ignoring ASCII case (`-name`, `-NAME`); every other row is
/// exact, so `-I` is not `-i`
fn flag_row(cmd: &str, flag: &str) -> Option<&'static Guess> {
    // a spelling that runs (`kill -9`) is no tip for the error of a line
    GUESSES.iter().find(|guess| {
        guess.answer == Answer::Teaches
            && matches!(guess.typed, Typed::Flag { cmd: name, flag: typed }
                if name == cmd
                    && (typed == flag || (is_powershell_style(typed) && typed.eq_ignore_ascii_case(flag))))
    })
}

/// The row for a value given to a flag
fn value_row(cmd: &str, flag: &str, value: &str) -> Option<&'static Guess> {
    GUESSES.iter().find(|guess| {
        matches!(guess.typed, Typed::Value { cmd: name, flag: typed, value: given }
            if name == cmd && typed == flag && given == value)
    })
}

/// Whether the command accepts the flag, with whatever meaning it has there
fn accepts(command: &clap::Command, flag: &str) -> bool {
    command.get_arguments().any(|arg| match flag.strip_prefix("--") {
        Some(long) => arg.get_long() == Some(long),
        None => {
            let mut letters = flag.chars().skip(1);
            matches!((letters.next(), letters.next()), (Some(short), None) if arg.get_short() == Some(short))
        }
    })
}

/// The first flag of the line that the command accepts and the table reads
/// differently (`on -i :3000` is `lsof -i :3000`, `ports -n` is `netstat -n`)
fn accepted_hit(command: &clap::Command, tail: &[String]) -> Option<Hit> {
    let cmd = command.get_name();
    tail.iter().enumerate().find_map(|(at, token)| {
        let flag = flag_name(token);
        let guess = flag_row(cmd, flag).filter(|_| accepts(command, flag))?;
        Some(Hit {
            guess,
            start: at,
            end: at + 1,
            attached: attached_value(token),
            claimed: false,
        })
    })
}

/// The `value` of a `--flag=value` token
fn attached_value(token: &str) -> Option<String> {
    token.split_once('=').map(|(_, value)| value.to_string())
}

/// The row for what clap refused as an unknown argument: the whole raw token,
/// then the flag clap read from it; a value it read as a flag (`--sort -cpu`)
/// or refused after a flag it did not know (`-o cpu`); and last a flag the
/// command accepts that the line reads differently
fn unknown_hit(command: &clap::Command, tail: &[String], unknown: &str) -> Option<Hit> {
    let cmd = command.get_name();
    let at = tail.iter().position(|token| spells(token, unknown))?;
    let token = flag_name(&tail[at]);
    let direct = [token, unknown]
        .into_iter()
        .find_map(|flag| flag_row(cmd, flag));
    if let Some(guess) = direct {
        return Some(Hit {
            guess,
            start: at,
            end: at + 1,
            attached: attached_value(&tail[at]),
            claimed: true,
        });
    }
    let after_flag = at.checked_sub(1).and_then(|before| {
        value_row(cmd, flag_name(&tail[before]), &tail[at]).map(|g| (g, before))
    });
    let before_value = tail
        .get(at + 1)
        .and_then(|next| value_row(cmd, token, next).map(|g| (g, at)));
    if let Some((guess, start)) = after_flag.or(before_value) {
        return Some(Hit {
            guess,
            start,
            end: start + 2,
            attached: None,
            claimed: true,
        });
    }
    accepted_hit(command, tail)
}

/// The row for a value clap refused (`list --sort rss`). With no value to name,
/// a value that is missing: a flag the command accepts
fn invalid_hit(command: &clap::Command, tail: &[String], value: Option<&str>) -> Option<Hit> {
    let Some(value) = value else {
        return accepted_hit(command, tail);
    };
    let cmd = command.get_name();
    tail.iter().enumerate().find_map(|(at, token)| {
        let flag = flag_name(token);
        let (guess, end) = match attached_value(token) {
            Some(given) => (
                value_row(cmd, flag, &given).filter(|_| given == value)?,
                at + 1,
            ),
            None => (
                value_row(cmd, flag, tail.get(at + 1)?).filter(|_| tail[at + 1] == value)?,
                at + 2,
            ),
        };
        Some(Hit {
            guess,
            start: at,
            end,
            attached: None,
            claimed: true,
        })
    })
}

/// The tip for a flag or a value clap refused: `kill --port 3000`,
/// `ports -tlnp`, `list --sort rss`. A row's words come from the tokens around
/// the flag, as typed; a row that owns the token but has no reading for the
/// line answers `Some` of an empty string, and a row for a flag the command
/// accepts answers `None` when it has no reading
fn flag_tip(args: &[String], kind: ErrorKind, unknown: Option<&str>) -> Option<String> {
    let at = args.iter().position(|arg| !arg.starts_with('-'))?;
    let command = Cli::command();
    let sub = command.find_subcommand(&args[at])?;
    let tail = &args[at + 1..];
    let hit = match kind {
        ErrorKind::UnknownArgument => unknown_hit(sub, tail, unknown?),
        ErrorKind::InvalidValue => invalid_hit(sub, tail, unknown),
        _ => accepted_hit(sub, tail),
    }?;
    let given: Vec<String> = hit
        .attached
        .into_iter()
        .chain(tail[hit.end..].iter().cloned())
        .collect();
    let cmd = if args[at] == "ps" {
        "ps"
    } else {
        sub.get_name()
    };
    let tip = (hit.guess.says)(&Context {
        args: &given,
        before: &tail[..hit.start],
        cmd,
    });
    (hit.claimed || !tip.is_empty()).then_some(tip)
}

/// A command's alias typed with no target: `proc i`
fn no_target_tip(args: &[String]) -> Option<String> {
    let at = args.iter().position(|arg| !arg.starts_with('-'))?;
    let row = GUESSES
        .iter()
        .find(|guess| matches!(guess.typed, Typed::NoTarget { alias } if alias == args[at]))?;
    Some((row.says)(&Context::after(&args[at + 1..])))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(words: &[&str]) -> Vec<String> {
        words.iter().map(|w| w.to_string()).collect()
    }

    fn tip(typed: &str, candidates: &[&str]) -> Vec<String> {
        typo_tip(typed, &names(candidates))
    }

    #[test]
    fn typo_gate_keeps_real_typos() {
        assert_eq!(tip("kil", &["kill"]), ["kill"]);
        assert_eq!(tip("fre", &["free", "freeze"]), ["free", "freeze"]);
        assert_eq!(tip("port", &["ports"]), ["ports"]);
        assert_eq!(tip("jsn", &["json"]), ["json"]);
        assert_eq!(tip("cp", &["cpu"]), ["cpu"]);
        assert_eq!(tip("%cpu", &["cpu"]), ["cpu"]);
        assert_eq!(tip("memory", &["mem"]), ["mem"]);
        assert_eq!(tip("pstree", &["tree"]), ["tree"]);
        assert_eq!(tip("cpu", &["min-cpu"]), ["min-cpu"]);
    }

    #[test]
    fn typo_gate_drops_the_wrong_tips() {
        assert!(tip("stat", &["stop"]).is_empty());
        assert!(tip("node", &["orphans"]).is_empty());
        assert!(tip("search", &["stop", "watch"]).is_empty());
        assert!(tip("resume", &["free", "tree", "stop"]).is_empty());
        assert!(tip("what", &["wait", "watch", "why"]).is_empty());
        assert!(tip("fuser", &["unstick", "for"]).is_empty());
    }

    #[test]
    fn typo_gate_names_the_closest_first_and_at_most_three() {
        assert_eq!(
            tip("fre", &["freeze", "free"]),
            ["free", "freeze"],
            "closest first"
        );
        assert_eq!(
            tip("tre", &["tree", "tree1", "tree2", "tree3"]),
            ["tree", "tree1", "tree2"]
        );
    }

    #[test]
    fn a_dash_is_not_part_of_the_spelling() {
        assert_eq!(tip("--jsn", &["--json"]), ["--json"]);
        assert_eq!(tip("--cpu", &["--min-cpu"]), ["--min-cpu"]);
    }

    #[test]
    fn a_one_letter_short_flag_gets_no_distance_tip() {
        assert!(tip("s", &["yes"]).is_empty());
        assert!(tip("-c", &["cmd"]).is_empty());
        assert!(tip("", &["cmd"]).is_empty());
    }

    #[test]
    fn edit_distance_counts_single_edits() {
        assert_eq!(edit_distance("kitten", "sitting"), 3);
        assert_eq!(edit_distance("", "ab"), 2);
        assert_eq!(edit_distance("same", "same"), 0);
    }

    #[test]
    fn plain_usage_never_shows_a_flag_the_user_did_not_type() {
        assert_eq!(
            plain_usage("kill").as_deref(),
            Some("Usage: proc kill [OPTIONS] <TARGET>...")
        );
        assert_eq!(
            plain_usage("k").as_deref(),
            Some("Usage: proc kill [OPTIONS] <TARGET>...")
        );
        assert_eq!(plain_usage("nope"), None);
    }

    #[test]
    fn a_word_has_the_shape_of_a_target() {
        for (word, shape) in [
            (":3000", Shape::Port),
            (":65535", Shape::Port),
            (":99999", Shape::Name),
            (":0", Shape::Name),
            (":", Shape::Name),
            ("1", Shape::Number),
            ("65535", Shape::Number),
            ("65536", Shape::BigNumber),
            ("99999999999999999999999", Shape::BigNumber),
            ("0", Shape::Name),
            ("3000/tcp", Shape::PortForm),
            ("3000/udp", Shape::PortForm),
            ("3000/icmp", Shape::Name),
            ("99999/tcp", Shape::Name),
            ("tcp:3000", Shape::PortForm),
            ("localhost:3000", Shape::PortForm),
            ("127.0.0.1:3000", Shape::PortForm),
            ("[::1]:3000", Shape::PortForm),
            ("host:99999", Shape::Name),
            ("host:name", Shape::Name),
            ("a b:3000", Shape::Name),
            ("3000-3005", Shape::PortRange),
            ("3000-99999", Shape::Name),
            ("node", Shape::Name),
            ("my-app", Shape::Name),
            ("", Shape::Name),
        ] {
            assert_eq!(shape_of(word), shape, "{word:?}");
        }
    }

    #[test]
    fn the_context_reads_what_was_typed_after_the_matched_token() {
        let args = names(&["-i", ":3000", "1234", "node", "--json"]);
        let context = Context::after(&args);
        assert_eq!(context.port(), Some(3000));
        assert_eq!(context.pid(), Some(1234));
        assert_eq!(context.name(), Some("node"));
        assert!(context.has("--json"));
        assert!(!context.has("--yes"));

        let args = names(&["tcp:8080", "99999999"]);
        let context = Context::after(&args);
        assert_eq!(context.port(), Some(8080));
        assert_eq!(context.pid(), Some(99_999_999));

        let args = names(&["-x"]);
        let context = Context::after(&args);
        assert_eq!(context.port(), None);
        assert_eq!(context.pid(), None);
        assert_eq!(context.name(), None);
    }

    /// The tip of the row typed as a verb, for the tokens after it
    fn says(verb: &str, tokens: &[&str]) -> String {
        let args = names(tokens);
        let row = GUESSES
            .iter()
            .find(|guess| matches!(guess.typed, Typed::Verb(name) if name == verb))
            .expect("a row for the verb");
        (row.says)(&Context::after(&args))
    }

    #[test]
    fn a_verb_row_builds_its_tip_from_the_users_own_values() {
        assert_eq!(
            says("lsof", &["-i", ":3000"]),
            "what is on port 3000: proc on :3000"
        );
        assert_eq!(
            says("lsof", &["-i:8080"]),
            "what is on port 8080: proc on :8080"
        );
        assert_eq!(
            says("lsof", &["-p", "1"]),
            "PID 1 with its open files and ports: proc info 1"
        );
        assert_eq!(
            says("lsof", &["-t", "-i", ":3000"]),
            "what is on port 3000: proc on :3000 (the PIDs are in its --json)"
        );
        // -p with no PID falls through to a port, and a line with neither says nothing
        assert_eq!(
            says("lsof", &["-p", "-i", "tcp:22"]),
            "what is on port 22: proc on :22"
        );
        assert_eq!(says("lsof", &["-n"]), "");
    }

    #[test]
    fn shape_of_reads_each_form() {
        for (word, shape) in [
            ("3000", Shape::Number),
            ("3000/tcp", Shape::PortForm),
            ("tcp:3000", Shape::PortForm),
            ("localhost:3000", Shape::PortForm),
            ("[::1]:3000", Shape::PortForm),
            ("3000-3005", Shape::PortRange),
            ("99999999", Shape::BigNumber),
            (":3000", Shape::Port),
            ("node", Shape::Name),
        ] {
            assert_eq!(shape_of(word), shape, "{word:?}");
        }
    }

    #[test]
    fn the_first_word_that_names_something_decides_the_reading() {
        assert_eq!(
            says("who", &["3000"]),
            "port 3000: proc on :3000; PID 3000: proc on 3000"
        );
        assert_eq!(says("who", &["99999999"]), "PID 99999999: proc on 99999999");
        assert_eq!(says("who", &["tcp:22"]), "what is on port 22: proc on :22");
        assert_eq!(
            says("find", &["my app"]),
            "processes named 'my app': proc by 'my app'"
        );
        // a range and a lone flag name nothing
        assert_eq!(says("who", &["3000-3005"]), "");
        assert_eq!(says("who", &["--verbose"]), "");
        // a number too long for a number is no PID either
        assert_eq!(says("who", &["99999999999999999999999"]), "");

        assert_eq!(says("show", &["1"]), "everything about PID 1: proc info 1");
        assert_eq!(
            says("show", &[":5000"]),
            "everything about what holds port 5000: proc info :5000"
        );
        assert_eq!(
            says("pid", &["node"]),
            "everything about node: proc info node"
        );
        assert_eq!(says("show", &[]), "");

        assert_eq!(
            says("port", &["3000"]),
            "port 3000: proc on :3000; every port: proc ports"
        );
        assert_eq!(
            says("port", &[":3000"]),
            "port 3000: proc on :3000; every port: proc ports"
        );
        assert_eq!(says("port", &["99999999"]), "");
        assert_eq!(says("port", &["node"]), "");
    }

    #[test]
    fn a_port_killer_frees_the_ports_it_was_given() {
        assert_eq!(
            says("kill-port", &["3000"]),
            "what holds port 3000, killed and checked free: proc free :3000"
        );
        assert_eq!(
            says("kill-port", &["3000", "4000"]),
            "what holds each port, killed and checked free: proc free :3000 :4000"
        );
        assert_eq!(
            says("kill-port", &["3000", "--method", "udp"]),
            "what holds port 3000, killed and checked free: proc free :3000; proc sees TCP ports only"
        );
        assert_eq!(says("kill-port", &["node"]), "");
        assert_eq!(
            says("portview", &["kill", "3000"]),
            "what holds port 3000, killed and checked free: proc free :3000"
        );
        assert_eq!(
            says("portview", &["node"]),
            "processes named node: proc by node"
        );
        assert_eq!(says("portview", &[]), "");
        assert_eq!(
            says("fuser", &["3000/tcp"]),
            "what holds port 3000: proc on :3000"
        );
        assert_eq!(says("fuser", &["-k"]), "");
    }

    #[test]
    fn a_name_killer_sends_term_and_a_flag_it_cannot_read_gets_no_tip() {
        assert_eq!(
            says("killall", &["node"]),
            "every process named node, sent TERM like killall: proc stop node (proc kill node sends KILL)"
        );
        assert_eq!(
            says("pkill", &["-f", "my app"]),
            "'my app' anywhere in the command line, like pkill -f: proc stop 'my app' --cmd (proc kill 'my app' --cmd sends KILL)"
        );
        // a signal proc has no spelling for, or a user filter, is a different
        // line: no tip. (KILL, STOP and CONT have one since R9: `-9` gives
        // `pkill -9 node` a tip, which this line asserted to be none)
        assert_eq!(says("pkill", &["-HUP", "node"]), "");
        assert_eq!(says("pkill", &["-1", "node"]), "");
        assert_eq!(says("pkill", &["-u", "root", "node"]), "");
        assert_eq!(says("killall", &["-f", "node"]), "");
        assert_eq!(says("pkill", &[]), "");
        assert_eq!(says("pgrep", &["-u", "root"]), "");
        assert_eq!(says("pgrep", &[]), "");
        assert_eq!(says("grep", &["-v", "node"]), "");
        assert_eq!(says("grep", &[]), "");
        assert_eq!(
            says("procs", &["--sortd", "cpu"]),
            "every process: proc list"
        );
    }

    #[test]
    fn pause_and_resume_name_the_targets_as_typed() {
        assert_eq!(
            says("pause", &["node", "--dry-run"]),
            "pausing is freeze: proc freeze node (proc thaw node resumes)"
        );
        assert_eq!(
            says("resume", &[":3000"]),
            "resuming is thaw: proc thaw :3000"
        );
        assert_eq!(says("pause", &["--dry-run"]), "");
        assert_eq!(says("resume", &[]), "");
    }

    #[test]
    fn htop_reads_a_pid_and_the_tree_flag() {
        assert_eq!(says("htop", &["-p", "1"]), "PID 1, live: proc watch 1");
        assert_eq!(
            says("htop", &["-p", "1,2"]),
            "a live view: proc watch (or proc top)"
        );
        assert_eq!(says("htop", &["-t"]), "the process tree: proc tree");
    }

    /// The tip for a whole line, as `main` asks for it
    fn line_tip(args: &[&str], kind: ErrorKind, unknown: Option<&str>) -> Option<String> {
        parse_error_tip(&names(args), kind, unknown)
    }

    #[test]
    fn a_line_with_no_row_gets_no_tip() {
        use ErrorKind::*;
        // a verb with no reading, a bare word with more words, a bare form no
        // row has, a flag, other kinds of error
        // a claimed verb with nothing to read is claimed too (`Some("")`: no tip
        // of any kind), except the typos the spec keeps, which go to the gate
        assert_eq!(
            line_tip(&["who"], InvalidSubcommand, Some("who")).as_deref(),
            Some("")
        );
        assert_eq!(
            line_tip(&["pkill"], InvalidSubcommand, Some("pkill")).as_deref(),
            Some("")
        );
        assert_eq!(
            line_tip(&["port", "--json"], InvalidSubcommand, Some("port")),
            None
        );
        assert_eq!(
            line_tip(&["who", "am", "i"], InvalidSubcommand, Some("who")).as_deref(),
            Some("")
        );
        assert_eq!(
            line_tip(&["stat", "1"], InvalidSubcommand, Some("stat")),
            None
        );
        assert_eq!(
            line_tip(&["3000/tcp"], InvalidSubcommand, Some("3000/tcp")),
            None
        );
        assert_eq!(
            line_tip(&["ports", "--bogus"], UnknownArgument, Some("--bogus")),
            None
        );
        assert_eq!(
            line_tip(&["ports", "99999999"], UnknownArgument, Some("99999999")),
            None
        );
        assert_eq!(
            line_tip(&["ports", "node"], UnknownArgument, Some("node")),
            None
        );
        assert_eq!(line_tip(&["info"], MissingRequiredArgument, None), None);
        assert_eq!(line_tip(&["--json"], MissingRequiredArgument, None), None);
        assert_eq!(line_tip(&["kill", "x"], InvalidValue, Some("x")), None);
        // the word clap named is not among the arguments, or no command came first
        assert_eq!(line_tip(&["x"], InvalidSubcommand, Some("y")), None);
        assert_eq!(line_tip(&["x"], UnknownArgument, Some("y")), None);
        assert_eq!(line_tip(&["3000"], UnknownArgument, Some("3000")), None);
        assert_eq!(line_tip(&["x"], InvalidSubcommand, None), None);
    }

    #[test]
    fn a_real_typo_of_a_command_is_left_to_the_did_you_mean() {
        use ErrorKind::*;
        assert_eq!(line_tip(&["lisst"], InvalidSubcommand, Some("lisst")), None);
        assert_eq!(line_tip(&["kil"], InvalidSubcommand, Some("kil")), None);
        assert_eq!(
            line_tip(&["node"], InvalidSubcommand, Some("node")).as_deref(),
            Some("processes named node: proc by node")
        );
        assert_eq!(
            line_tip(&["3000", "--json"], InvalidSubcommand, Some("3000")).as_deref(),
            Some("port 3000: proc on :3000; PID 3000: proc on 3000")
        );
    }

    /// The tip for a whole line on a machine whose listening ports are
    /// `listening` and whose running PIDs are `running`
    fn tip_here(
        args: &[&str],
        unknown: &str,
        ports: &mut PortReading,
        running: &[u32],
    ) -> Option<String> {
        let running = running.to_vec();
        parse_error_tip_here(
            &names(args),
            ErrorKind::InvalidSubcommand,
            Some(unknown),
            ports,
            move |pid| running.contains(&pid),
        )
    }

    #[test]
    fn a_number_names_only_the_reading_this_machine_has() {
        let both = "port 3000: proc on :3000; PID 3000: proc on 3000";
        // a port something listens on, and no such PID: the port alone
        let mut ports = reading_of(vec![holder(3000, 4242, "node")]);
        assert_eq!(
            tip_here(&["3000"], "3000", &mut ports, &[]).as_deref(),
            Some("what is on port 3000: proc on :3000")
        );
        // the verbs that read a number the same way narrow it the same way
        let mut ports = reading_of(vec![holder(3000, 4242, "node")]);
        assert_eq!(
            tip_here(&["who", "3000"], "who", &mut ports, &[]).as_deref(),
            Some("what is on port 3000: proc on :3000")
        );
        // a running PID, and nothing on the port: the PID alone
        let mut ports = reading_of(vec![]);
        assert_eq!(
            tip_here(&["3000"], "3000", &mut ports, &[3000]).as_deref(),
            Some("PID 3000: proc on 3000")
        );
        // both, or neither: both readings, as before
        let mut ports = reading_of(vec![holder(3000, 4242, "node")]);
        assert_eq!(
            tip_here(&["3000"], "3000", &mut ports, &[3000]).as_deref(),
            Some(both)
        );
        let mut ports = reading_of(vec![]);
        assert_eq!(
            tip_here(&["3000"], "3000", &mut ports, &[]).as_deref(),
            Some(both)
        );
        // a port in use by a process proc can't see is a port in use
        let mut ports = PortReading::with(vec![], |_| Some(Unseen::OtherUser));
        assert_eq!(
            tip_here(&["3000"], "3000", &mut ports, &[]).as_deref(),
            Some("what is on port 3000: proc on :3000")
        );
        // a table that can't be read says nothing either way: both readings
        let mut ports = PortReading::failing();
        assert_eq!(
            tip_here(&["3000"], "3000", &mut ports, &[3000]).as_deref(),
            Some(both)
        );
    }

    #[test]
    fn only_a_number_with_two_readings_reads_the_machine() {
        // a name, a port, a number too big to be a port, and another kind of
        // tip about a number keep their tip and read no table; a number with
        // two readings reads the table once and looks its PID up once
        for (args, unknown, reads) in [
            (&["node"][..], "node", false),
            (&["who", ":3000"][..], "who", false),
            (&["who", "99999999"][..], "who", false),
            (&["lisst"][..], "lisst", false),
            (&["3000"][..], "3000", true),
        ] {
            let mut ports = reading_of(vec![holder(3000, 4242, "node")]);
            let asked = std::cell::Cell::new(0);
            let tip = parse_error_tip_here(
                &names(args),
                ErrorKind::InvalidSubcommand,
                Some(unknown),
                &mut ports,
                |_| {
                    asked.set(asked.get() + 1);
                    true
                },
            );
            if !reads {
                assert_eq!(
                    tip,
                    parse_error_tip(&names(args), ErrorKind::InvalidSubcommand, Some(unknown)),
                    "{args:?}"
                );
            }
            assert_eq!(
                ports.reads(),
                usize::from(reads),
                "{args:?}: port table reads"
            );
            assert_eq!(asked.get(), usize::from(reads), "{args:?}: PID lookups");
        }
    }

    #[test]
    fn a_positional_a_command_does_not_take_names_the_port() {
        use ErrorKind::*;
        assert_eq!(
            line_tip(&["ports", "-l", "3000"], UnknownArgument, Some("3000")).as_deref(),
            Some("proc ports lists every port; one port is proc on :3000")
        );
        assert_eq!(
            line_tip(&["i"], MissingRequiredArgument, None).as_deref(),
            Some("i is info, which needs a target: proc info node; processes in a directory are proc in .")
        );
        // the word before it is no command, so nothing says which one refused it
        assert_eq!(
            line_tip(&["foo", "3000"], UnknownArgument, Some("3000")),
            None
        );
        // a row asked about a word that names no port says nothing
        let row = GUESSES
            .iter()
            .find(|guess| matches!(guess.typed, Typed::Extra { .. }))
            .expect("a row for a positional");
        assert_eq!((row.says)(&Context::after(&[])), "");
    }

    #[test]
    fn a_path_or_a_phrase_is_no_name_to_look_up() {
        // `find . -name foo`, `find /var/log`, `who am i`: R4, no tip
        assert_eq!(says("find", &[".", "-name", "foo"]), "");
        assert_eq!(says("find", &["/tmp"]), "");
        assert_eq!(says("find", &["./app"]), "");
        assert_eq!(says("find", &["..\\app"]), "");
        assert_eq!(says("who", &["am", "i"]), "");
        assert_eq!(says("find", &["node", "-name", "x"]), "");
        assert_eq!(says("show", &["/tmp"]), "");
        // one word is still a name
        assert_eq!(
            says("find", &["node"]),
            "processes named node: proc by node"
        );
    }

    #[test]
    fn a_udp_port_gets_the_tcp_caveat() {
        let tcp_only = "; proc sees TCP ports only";
        assert_eq!(
            says("fuser", &["53/udp"]),
            format!("what holds port 53: proc on :53{tcp_only}")
        );
        assert_eq!(
            says("fuser", &["-k", "53/udp"]),
            format!("what holds port 53, killed and checked free: proc free :53{tcp_only}")
        );
        assert_eq!(
            says("lsof", &["-i", "udp:53"]),
            format!("what is on port 53: proc on :53{tcp_only}")
        );
        assert_eq!(
            says("lsof", &["-t", "-iUDP:53"]),
            format!("what is on port 53: proc on :53 (the PIDs are in its --json){tcp_only}")
        );
        assert_eq!(
            says("kill-port", &["3000", "--method=udp"]),
            format!("what holds port 3000, killed and checked free: proc free :3000{tcp_only}")
        );
        assert_eq!(
            says("who", &["53/udp"]),
            format!("what is on port 53: proc on :53{tcp_only}")
        );
        assert_eq!(
            says("show", &["udp:53"]),
            format!("everything about what holds port 53: proc info :53{tcp_only}")
        );
        assert_eq!(
            says("port", &["53/udp"]),
            format!("port 53: proc on :53; every port: proc ports{tcp_only}")
        );
    }

    #[test]
    fn a_flag_row_owns_its_token_and_an_accepted_flag_only_reads_the_line() {
        use ErrorKind::*;
        // the token clap refused is the row's: no reading is `Some("")`, so the
        // gate does not add a "did you mean"
        assert_eq!(
            line_tip(&["kill", "--port", "http"], UnknownArgument, Some("--port")),
            Some(String::new())
        );
        // a flag the command accepts (`ports -n 5`) is proc's own: with no
        // reading the line is left to the gate
        assert_eq!(
            line_tip(
                &["ports", "-n", "5", "--jsn"],
                UnknownArgument,
                Some("--jsn")
            ),
            None
        );
        // the whole raw token, then the flag clap read from it
        assert_eq!(
            line_tip(&["ps", "-aux"], UnknownArgument, Some("-a")).as_deref(),
            Some("proc ps already lists every process, like ps -ef")
        );
        // a word that is no command has no flags to read
        assert_eq!(
            line_tip(&["zzz", "--port", "1"], UnknownArgument, Some("--port")),
            None
        );
        // a value clap refused is read with the flag before it
        assert_eq!(
            line_tip(&["list", "--sort", "bogus"], InvalidValue, Some("bogus")),
            None
        );
    }

    /// The constructors are `const fn`, so building `GUESSES` runs them at compile
    /// time: call each at runtime so their lines are covered
    #[test]
    fn the_constructors_set_what_they_say() {
        fn says(_: &Context) -> String {
            "tip".to_string()
        }
        let row = teaches(Typed::Verb("x"), "x", says);
        assert_eq!(row.answer, Answer::Teaches);
        assert_eq!(row.from, "x");
        assert_eq!(row.typed, Typed::Verb("x"));
        let row = flag("kill", "--port", "from", says);
        assert_eq!(row.answer, Answer::Teaches);
        assert_eq!(
            row.typed,
            Typed::Flag {
                cmd: "kill",
                flag: "--port"
            }
        );
        let row = value("list", "--sort", "rss", "from", says);
        assert_eq!(
            row.typed,
            Typed::Value {
                cmd: "list",
                flag: "--sort",
                value: "rss"
            }
        );
        assert_eq!((row.says)(&Context::after(&[])), "tip");
    }

    #[test]
    fn a_pid_flag_with_no_number_has_no_pid() {
        let args = names(&["node"]);
        assert_eq!(pid_after(&Context::after(&args)), None);
        let args = names(&["12"]);
        assert_eq!(pid_after(&Context::after(&args)), Some(12));
    }

    #[test]
    fn no_verb_of_the_table_is_a_command() {
        let cli = Cli::command();
        for guess in GUESSES {
            if let Typed::Verb(verb) = guess.typed {
                assert!(cli.find_subcommand(verb).is_none(), "{verb}");
            }
        }
    }

    /// Two spellings of a verb that differ only by case would be one verb, found
    /// first-come: the table keeps one lowercase spelling of each
    #[test]
    fn no_two_verbs_differ_only_by_case() {
        let verbs: Vec<&str> = GUESSES
            .iter()
            .filter_map(|guess| match guess.typed {
                Typed::Verb(verb) => Some(verb),
                _ => None,
            })
            .collect();
        for (at, verb) in verbs.iter().enumerate() {
            assert_eq!(*verb, verb.to_ascii_lowercase(), "{verb} is not lowercase");
            for other in &verbs[at + 1..] {
                assert!(!verb.eq_ignore_ascii_case(other), "{verb} and {other}");
            }
        }
    }

    #[test]
    fn a_verb_is_found_ignoring_case() {
        let args = names(&["Stop-Process", "1234"]);
        let tip = verb_tip(&args, "Stop-Process").expect("a tip");
        assert!(tip.starts_with("Stop-Process is KILL"), "{tip}");
        let args = names(&["TASKKILL", "/PID", "1234"]);
        assert!(verb_tip(&args, "TASKKILL").is_some());
        let args = names(&["LSOF", "-i", ":3000"]);
        assert_eq!(
            verb_tip(&args, "LSOF").as_deref(),
            Some("what is on port 3000: proc on :3000")
        );
    }

    #[test]
    fn a_kept_typo_keeps_its_did_you_mean_in_any_case() {
        for verb in ["port", "Port", "PORT"] {
            let args = names(&[verb]);
            assert_eq!(verb_tip(&args, verb), None, "{verb}");
        }
    }

    #[test]
    fn a_repeated_id_of_get_process_has_no_reading() {
        assert_eq!(says("get-process", &["-Id", "1", "-Id", "2"]), "");
        assert_eq!(says("get-process", &["-Name", "a", "-Name", "b"]), "");
    }

    #[test]
    fn powershell_style_is_the_only_case_free_flag() {
        for flag in ["-Id", "-Name", "-Force", "-Confirm", "-IncludeUserName"] {
            assert!(is_powershell_style(flag), "{flag}");
        }
        for flag in ["-KILL", "-A", "-C", "-ef", "-I", "-id", "--Name", "-", "Id"] {
            assert!(!is_powershell_style(flag), "{flag}");
        }
        // a PowerShell parameter matches in any case
        assert!(flag_row("kill", "-name").is_some());
        assert!(flag_row("kill", "-NAME").is_some());
        assert!(flag_row("list", "-id").is_some());
        // every other entry is exact
        assert!(flag_row("kill", "-KILL").is_some());
        assert!(flag_row("kill", "-kill").is_none());
        assert!(flag_row("list", "-ef").is_some());
        assert!(flag_row("list", "-EF").is_none());
        assert!(flag_row("kill", "-I").is_none());
        // and the whole table: no flag outside the style is found by its other case
        for guess in GUESSES {
            let Typed::Flag { cmd, flag } = guess.typed else {
                continue;
            };
            let swapped: String = flag
                .chars()
                .map(|c| {
                    if c.is_ascii_uppercase() {
                        c.to_ascii_lowercase()
                    } else {
                        c.to_ascii_uppercase()
                    }
                })
                .collect();
            let taken = GUESSES
                .iter()
                .any(|other| matches!(other.typed, Typed::Flag { cmd: c, flag: f } if c == cmd && f == swapped));
            if !is_powershell_style(flag) && !taken {
                assert!(flag_row(cmd, &swapped).is_none(), "{cmd} {flag}");
            }
        }
    }

    #[test]
    fn taskkill_reads_only_its_tldr_switches() {
        assert_eq!(
            says("taskkill", &["/PID", "1234"]),
            "without /F, taskkill asks the program to close, like proc stop: proc stop 1234 (proc kill 1234 forces)"
        );
        assert_eq!(
            says("taskkill", &["/pid", "1234", "/f"]),
            "taskkill /F is proc kill: proc kill 1234 (proc asks first; --yes skips the question)"
        );
        assert_eq!(
            says("taskkill", &["/IM", "node.exe", "/T"]),
            "proc stop node.exe stops node.exe only, not its children; to see them: proc tree node.exe"
        );
        assert_eq!(
            says("taskkill", &["/PID", "1234", "/T", "/F"]),
            "proc kill 1234 kills PID 1234 only, not its children; to see them: proc tree 1234"
        );
        assert_eq!(
            says("taskkill", &["/PID", "1234", "/IM", "node.exe", "/PID", "5678", "/F"]),
            "taskkill /F is proc kill: proc kill 1234 node.exe 5678 (proc asks first; --yes skips the question)"
        );
        // proc's own flags, which a test or a script adds, are not the tool's
        assert_eq!(
            says("taskkill", &["/PID", "1234", "/F", "--json"]),
            "taskkill /F is proc kill: proc kill 1234 (proc asks first; --yes skips the question)"
        );
        for tokens in [
            &["/FI", "x"][..],
            &["/S", "s"],
            &["/IM", "*"],
            &["/IM", "node*"],
            &["/IM", "a,b"],
            &["/IM", "1234"],
            &["/IM", "./node"],
            &["/IM"],
            &["/PID", "node"],
            &["/PID"],
            &["node"],
            &["/F"],
            &[],
        ] {
            assert_eq!(says("taskkill", tokens), "", "{tokens:?}");
        }
    }

    #[test]
    fn tasklist_reads_only_its_format() {
        assert_eq!(says("tasklist", &[]), "every process: proc list");
        for format in ["TABLE", "list", "List"] {
            assert_eq!(
                says("tasklist", &["/FO", format]),
                "every process: proc list",
                "{format}"
            );
        }
        assert_eq!(
            says("tasklist", &["/fo", "csv"]),
            "every process as data: proc list --json (JSON, not CSV)"
        );
        for tokens in [
            &["/V"][..],
            &["/FO", "XML"],
            &["/FO"],
            &["/FI", "IMAGENAME eq node.exe"],
            &["/FO", "CSV", "/V"],
        ] {
            assert_eq!(says("tasklist", tokens), "", "{tokens:?}");
        }
    }

    #[test]
    fn stop_process_reads_only_the_parameters_of_microsofts_examples() {
        let kill = |target: &str| {
            format!(
                "Stop-Process is KILL, like proc kill: proc kill {target} (proc asks first; --yes skips the question)"
            )
        };
        assert_eq!(
            says("stop-process", &["-Name", "node", "-Force"]),
            kill("node")
        );
        assert_eq!(
            says("stop-process", &["-name", "Node.exe"]),
            kill("Node.exe")
        );
        assert_eq!(says("stop-process", &["1234"]), kill("1234"));
        assert_eq!(
            says("stop-process", &["-Id", "1234", "-Confirm", "-PassThru"]),
            kill("1234")
        );
        assert_eq!(
            says("stop-process", &["-Id", "1234", "-Name", "node"]),
            kill("1234 node")
        );
        for tokens in [
            &["node"][..],
            &["-Name", "node,python"],
            &["-Name", "node*"],
            &["-Name", "1234"],
            &["-Name"],
            &["-Id", "node"],
            &["-Id"],
            &["-Force"],
            &["-Id", "1234", "-WhatIf"],
            &[],
        ] {
            assert_eq!(says("stop-process", tokens), "", "{tokens:?}");
        }
    }

    #[test]
    fn get_process_reads_only_the_parameters_of_microsofts_examples() {
        assert_eq!(says("get-process", &[]), "every process: proc list");
        assert_eq!(
            says("get-process", &["-IncludeUserName"]),
            "every process, with its user: proc list"
        );
        for tokens in [
            &["-Name", "node"][..],
            &["node"],
            &["-Name", "node", "-IncludeUserName"],
            &["-includeusername", "node"],
        ] {
            assert_eq!(
                says("get-process", tokens),
                "processes named node: proc by node",
                "{tokens:?}"
            );
        }
        assert_eq!(
            says("get-process", &["-Id", "1234"]),
            "everything about PID 1234: proc info 1234"
        );
        for tokens in [
            &["-Name", "node*"][..],
            &["-Module"],
            &["-Id", "node"],
            &["-Id"],
            &["-Name"],
            &["-Name", "node", "other"],
            &["-Name", "node", "-Id", "1"],
            &["1234"],
        ] {
            assert_eq!(says("get-process", tokens), "", "{tokens:?}");
        }
    }

    #[test]
    fn the_powershell_parameters_of_proc_s_own_verbs_read_the_line_around_them() {
        let says_after = |cmd: &'static str, flag: &'static str, after: &[&str]| {
            let args = names(after);
            let row = flag_row(cmd, flag).expect("a row for the flag");
            (row.says)(&Context {
                args: &args,
                before: &[],
                cmd,
            })
        };
        assert_eq!(
            says_after("kill", "-Name", &["node"]),
            "a name is a target: proc kill node"
        );
        assert_eq!(
            says_after("kill", "-Name", &["node", "-force"]),
            "a name is a target: proc kill node; proc kill always forces"
        );
        assert_eq!(
            says_after("kill", "-Name", &["node", "-Force", "-Confirm"]),
            "a name is a target: proc kill node; proc kill asks before it kills anything"
        );
        assert_eq!(
            says_after("kill", "-Name", &["node", "--json"]),
            "a name is a target: proc kill node"
        );
        for after in [
            &["node", "-WhatIf"][..],
            &["node", "other"],
            &["node*"],
            &["1234"],
            &[],
        ] {
            assert_eq!(says_after("kill", "-Name", after), "", "{after:?}");
        }
        assert_eq!(
            says_after("kill", "-Id", &["1234"]),
            "a PID is a target, the number itself: proc kill 1234"
        );
        assert_eq!(
            says_after(
                "kill",
                "-Id",
                &["1234", "-force", "-Confirm", "-PassThru", "--json"]
            ),
            "a PID is a target, the number itself: proc kill 1234"
        );
        for after in [&["1234", "-WhatIf"][..], &["node"], &["1234", "5"], &[]] {
            assert_eq!(says_after("kill", "-Id", after), "", "{after:?}");
        }
        // `ps` reaches the entry of `list` and still says proc list
        let args = names(&["node"]);
        let ps = Context {
            args: &args,
            before: &[],
            cmd: "ps",
        };
        let row = flag_row("list", "-Name").expect("a row for -Name");
        assert_eq!((row.says)(&ps), "a name is a target: proc list node");
        for after in [
            &["node", "-IncludeUserName"][..],
            &["node*"],
            &["1234"],
            &[],
        ] {
            assert_eq!(says_after("list", "-Name", after), "", "{after:?}");
        }
        assert_eq!(
            says_after("list", "-Id", &["1234"]),
            "a PID is a target: proc info 1234"
        );
        assert_eq!(
            says_after("list", "-Id", &["1234", "--json"]),
            "a PID is a target: proc info 1234"
        );
        for after in [&["1234", "-Module"][..], &["node"], &["1234", "5"], &[]] {
            assert_eq!(says_after("list", "-Id", after), "", "{after:?}");
        }
    }

    /// A tool that only reads (`tasklist`, `Get-Process`) must never teach an
    /// acting verb
    #[test]
    fn windows_reading_habits_name_no_acting_verb() {
        let acting = [
            "proc kill",
            "proc stop",
            "proc free",
            "proc freeze",
            "proc unstick",
        ];
        let lines: [(&str, &[&[&str]]); 2] = [
            (
                "tasklist",
                &[&[], &["/FO", "CSV"], &["/FO", "TABLE"], &["/fo", "list"]],
            ),
            (
                "get-process",
                &[
                    &[],
                    &["-IncludeUserName"],
                    &["-Name", "node"],
                    &["node"],
                    &["-Id", "1234"],
                    &["-Name", "node", "-IncludeUserName"],
                ],
            ),
        ];
        let mut exercised = Vec::new();
        for guess in GUESSES {
            let Typed::Verb(verb) = guess.typed else {
                continue;
            };
            if !(guess.from.starts_with("tasklist") || guess.from.starts_with("Get-Process")) {
                continue;
            }
            let mut tried = 0;
            let (_, rows) = lines
                .iter()
                .find(|(name, _)| *name == verb)
                .expect("lines for the verb");
            for tokens in *rows {
                let said = says(verb, tokens);
                assert!(!said.is_empty(), "{verb} {tokens:?}");
                for verb_said in acting {
                    assert!(!said.contains(verb_said), "{verb} {tokens:?}: {said}");
                }
                tried += 1;
            }
            assert!(tried > 0, "{verb} was not exercised");
            exercised.push(verb);
        }
        // every reading entry of the table was exercised, and each has lines here
        assert_eq!(exercised.len(), lines.len(), "{exercised:?}");
    }

    fn holder(port: u16, pid: u32, name: &str) -> PortInfo {
        PortInfo {
            port,
            protocol: crate::core::Protocol::Tcp,
            pid,
            process_name: name.to_string(),
            address: None,
        }
    }

    /// A reading of `listening` where nothing is ever in use by a process proc
    /// can't see, so a test does not ask the machine it runs on
    fn reading_of(listening: Vec<PortInfo>) -> PortReading {
        PortReading::with(listening, |_| None)
    }

    #[test]
    fn port_spelling_reads_each_form() {
        for word in [
            "3000",
            "3000/tcp",
            "3000/udp",
            "tcp:3000",
            "localhost:3000",
            "127.0.0.1:3000",
            "[::1]:3000",
        ] {
            assert_eq!(port_spelling(word), Some(3000), "{word}");
        }
        for word in [
            "0",
            "65536",
            "node",
            ":3000",
            "99999999",
            "3000-3005",
            "3000/icmp",
            "",
        ] {
            assert_eq!(port_spelling(word), None, "{word:?}");
        }
    }

    #[test]
    fn a_number_that_matches_no_pid_names_both_spellings() {
        let mut ports = reading_of(vec![]);
        assert_eq!(
            target_hint("3000", &mut ports).as_deref(),
            Some(
                "3000 is a PID to proc; port 3000 would be :3000, and nothing listens on it either"
            )
        );
        let mut ports = reading_of(vec![holder(3000, 4242, "node")]);
        assert_eq!(
            target_hint("3000", &mut ports).as_deref(),
            Some(
                "3000 is a PID to proc; port 3000 is :3000, held by node (PID 4242): proc on :3000"
            )
        );
        // two holders, PID ascending whatever order the table gave
        let mut ports = reading_of(vec![holder(3000, 9, "python"), holder(3000, 4242, "node")]);
        assert_eq!(
            target_hint("3000", &mut ports).as_deref(),
            Some("3000 is a PID to proc; port 3000 is :3000, held by python (PID 9), node (PID 4242): proc on :3000")
        );
    }

    #[test]
    fn a_spelled_port_is_a_name_to_proc() {
        let mut ports = reading_of(vec![]);
        assert_eq!(
            target_hint("3000/tcp", &mut ports).as_deref(),
            Some("'3000/tcp' is a name to proc; port 3000 would be :3000, and nothing listens on it either")
        );
        assert_eq!(
            target_hint("tcp:3000", &mut ports).as_deref(),
            Some("'tcp:3000' is a name to proc; port 3000 would be :3000, and nothing listens on it either")
        );
        assert_eq!(
            target_hint("localhost:3000", &mut ports).as_deref(),
            Some("'localhost:3000' is a name to proc; port 3000 would be :3000, on every address, and nothing listens on it either")
        );
        let mut ports = reading_of(vec![holder(3000, 4242, "node")]);
        assert_eq!(
            target_hint("[::1]:3000", &mut ports).as_deref(),
            Some("'[::1]:3000' is a name to proc; port 3000 is :3000, on every address, held by node (PID 4242): proc on :3000")
        );
    }

    #[test]
    fn a_udp_spelling_says_proc_sees_tcp_only() {
        let mut ports = reading_of(vec![holder(53, 4242, "named")]);
        assert_eq!(
            target_hint("53/udp", &mut ports).as_deref(),
            Some("'53/udp' is a name to proc; port 53 is :53, held by named (PID 4242): proc on :53; proc sees TCP ports only")
        );
    }

    #[test]
    fn a_range_is_a_name_and_reads_no_port() {
        let mut ports = reading_of(vec![holder(3001, 4242, "node")]);
        assert_eq!(
            target_hint("3000-3005", &mut ports).as_deref(),
            Some("'3000-3005' is a name to proc; ports go one by one (:3000 :3001 ...), and proc ports --range 3000-3005 lists what holds them")
        );
        assert_eq!(ports.reads(), 0);
        // a range that runs backwards gets no hint, and neither does a one-port
        // range: `ports --range 3000-3000` parses, but a text that says "ports go
        // one by one" would describe nothing the person got wrong
        assert_eq!(target_hint("3005-3000", &mut ports), None);
        assert_eq!(target_hint("3000-3000", &mut ports), None);
        assert_eq!(ports.reads(), 0);
    }

    #[test]
    fn a_range_is_one_only_when_it_runs_up() {
        assert_eq!(port_range("3000-3005"), Some((3000, 3005)));
        assert_eq!(port_range("3005-3000"), None);
        assert_eq!(port_range("3000-3000"), None);
        assert_eq!(port_range("3000-99999"), None);
        assert_eq!(port_range("3000"), None);
    }

    #[test]
    fn free_says_a_number_is_a_port_written_with_a_colon() {
        assert_eq!(
            free_takes_ports(&names(&["3000"])),
            "proc free takes ports, written :3000: proc free :3000 (got '3000'; PID 3000 is proc kill 3000)"
        );
        // a spelling of a port from another tool
        assert_eq!(
            free_takes_ports(&names(&["3000/tcp"])),
            "proc free takes ports, written :3000: proc free :3000 (got '3000/tcp')"
        );
        assert_eq!(
            free_takes_ports(&names(&["localhost:3000"])),
            "proc free takes ports, written :3000: proc free :3000 (got 'localhost:3000')"
        );
        // several: every one of them as a port
        assert_eq!(
            free_takes_ports(&names(&["3000", "4000"])),
            "proc free takes ports, written :3000: proc free :3000 :4000"
        );
        assert_eq!(
            free_takes_ports(&names(&[":3000", "4000"])),
            "proc free takes ports, written :4000: proc free :3000 :4000"
        );
    }

    #[test]
    fn free_lists_the_ports_of_a_range_one_by_one() {
        assert_eq!(
            free_takes_ports(&names(&["3000-3005"])),
            "proc free takes each port: proc free :3000 :3001 ... (got '3000-3005'); proc ports --range 3000-3005 shows what holds them"
        );
    }

    #[test]
    fn free_keeps_its_old_message_where_a_port_is_not_what_was_meant() {
        let old = |got: &str| {
            format!("proc free only works with port targets (e.g. :3000), got '{got}'. Use proc kill for processes.")
        };
        assert_eq!(free_takes_ports(&names(&["node"])), old("node"));
        // a number no port has, a range that runs backwards or is one port
        assert_eq!(free_takes_ports(&names(&["99999999"])), old("99999999"));
        assert_eq!(free_takes_ports(&names(&["3005-3000"])), old("3005-3000"));
        assert_eq!(free_takes_ports(&names(&["3000-3000"])), old("3000-3000"));
        // a name among the ports: the name is the refused one
        assert_eq!(free_takes_ports(&names(&[":3000", "node"])), old("node"));
        // control characters in what was typed are shown escaped
        assert!(!free_takes_ports(&names(&["a\u{1b}b"])).contains('\u{1b}'));
    }

    #[test]
    fn a_number_above_65535_gets_no_hint() {
        let mut ports = reading_of(vec![]);
        assert_eq!(target_hint("99999999", &mut ports), None);
        assert_eq!(target_hint("65536", &mut ports), None);
        assert_eq!(target_hint("0", &mut ports), None);
        assert_eq!(ports.reads(), 0);
    }

    #[test]
    fn a_name_gets_no_hint() {
        let mut ports = reading_of(vec![]);
        assert_eq!(target_hint("node", &mut ports), None);
        assert_eq!(ports.reads(), 0);
    }

    #[test]
    fn an_empty_port_gets_its_own_hint() {
        let mut ports = reading_of(vec![]);
        assert_eq!(
            target_hint(":3000", &mut ports).as_deref(),
            Some("nothing listens on port 3000")
        );
        // a port that has a holder was not found for another reason: no claim
        let mut ports = reading_of(vec![holder(3000, 4242, "node")]);
        assert_eq!(target_hint(":3000", &mut ports), None);
        let mut ports = PortReading::failing();
        assert_eq!(target_hint(":3000", &mut ports), None);
    }

    #[test]
    fn many_targets_read_the_table_once() {
        let mut ports = reading_of(vec![holder(4000, 7, "node")]);
        assert_eq!(ports.reads(), 0);
        for target in ["3000", "4000", "3000/tcp"] {
            assert!(target_hint(target, &mut ports).is_some(), "{target}");
        }
        assert_eq!(ports.reads(), 1);
    }

    #[test]
    fn an_unreadable_table_falls_back_to_the_spelling() {
        let mut ports = PortReading::failing();
        assert_eq!(
            target_hint("3000", &mut ports).as_deref(),
            Some("3000 is a PID to proc; port 3000 is :3000")
        );
        assert_eq!(
            target_hint("3000/tcp", &mut ports).as_deref(),
            Some("'3000/tcp' is a name to proc; port 3000 is :3000")
        );
        // it failed once, and is not tried again
        assert_eq!(ports.reads(), 1);
    }

    #[test]
    fn a_port_proc_cant_see_is_not_called_empty() {
        use crate::core::Unseen;
        let mut ports = PortReading::with(vec![], |_| Some(Unseen::OtherUser));
        assert_eq!(
            target_hint("3000", &mut ports).as_deref(),
            Some("3000 is a PID to proc; port 3000 is :3000, in use by a process proc can't see (see proc on :3000)")
        );
        // a system that hides other users' sockets: proc can't tell, and says so
        let mut ports = PortReading::with(vec![], |_| Some(Unseen::Hidden("security.curtain=1")));
        assert_eq!(
            target_hint("3000", &mut ports).as_deref(),
            Some("3000 is a PID to proc; port 3000 is :3000; proc can't tell whether port 3000 is in use: this system hides other users' sockets (security.curtain=1)")
        );
        // `:3000` itself is found by `proc` as unseen, never as empty
        assert_eq!(target_hint(":3000", &mut ports), None);
        // a port with a holder is not asked about
        let mut ports =
            PortReading::with(vec![holder(3000, 4, "node")], |_| Some(Unseen::OtherUser));
        assert_eq!(
            target_hint("3000", &mut ports).as_deref(),
            Some("3000 is a PID to proc; port 3000 is :3000, held by node (PID 4): proc on :3000")
        );
    }

    #[test]
    fn a_reading_made_of_a_listing_already_read_is_not_read_again() {
        // the constructor a command that read the socket table already uses
        let mut ports = PortReading::of(vec![holder(3000, 4, "node")]);
        assert_eq!(
            ports.holders(3000),
            Holders::Held(vec![("node".to_string(), 4)])
        );
        assert_eq!(ports.reads(), 1);
    }

    #[test]
    fn the_lazy_reading_reads_nothing_until_asked() {
        let ports = PortReading::lazy();
        assert_eq!(ports.reads(), 0);
    }

    #[test]
    fn typed_text_cannot_forge_a_hint_line() {
        let mut ports = reading_of(vec![]);
        let forged = "3000/tcp\n  Try: proc kill :1 --yes";
        assert_eq!(target_hint(forged, &mut ports), None);
        // a host with a control character in it is quoted with the character escaped
        let hint = target_hint("\u{1b}[31m\u{7}:3000", &mut ports);
        let hint = hint.expect("a host form is a port spelling");
        assert!(
            !hint.contains('\u{1b}') && !hint.contains('\u{7}'),
            "{hint:?}"
        );
        assert!(!hint.contains('\n'), "{hint:?}");
        assert!(
            hint.starts_with("'\\x1b[31m\\x07:3000' is a name to proc"),
            "{hint}"
        );
    }

    #[test]
    fn target_hints_share_one_reading() {
        let mut ports = reading_of(vec![]);
        let hints = target_hints(
            &names(&["3000", "node", "4000", "99999999", "3000-3005"]),
            &mut ports,
        );
        assert_eq!(hints.len(), 3, "{hints:?}");
        assert_eq!(ports.reads(), 1);
    }

    /// A process record with `pid` and `name`, for the both-readings note
    fn process(pid: u32, name: &str) -> Process {
        Process {
            pid,
            name: name.to_string(),
            exe_path: None,
            cwd: None,
            command: None,
            argv0: None,
            raw: None,
            cpu_percent: 0.0,
            memory_mb: 0.0,
            status: crate::core::ProcessStatus::Running,
            user: None,
            parent_pid: None,
            start_time: None,
            uptime_secs: None,
            parent_name: None,
            cpu_time_secs: None,
            open_files: None,
            child_count: None,
            runs_proc: false,
        }
    }

    #[test]
    fn a_number_that_is_a_pid_and_another_process_s_port_says_both() {
        let node = process(5000, "node");
        let mut ports = reading_of(vec![holder(5000, 671, "ControlCenter")]);
        assert_eq!(
            both_readings("5000", &node, &mut ports).as_deref(),
            Some("5000 is PID 5000 (node); port 5000 is :5000, held by ControlCenter (PID 671): proc on :5000")
        );
        assert_eq!(ports.reads(), 1);
        // the process itself holds the port too: the note is about the other
        // holders, so it names only them
        let mut ports = reading_of(vec![
            holder(5000, 671, "ControlCenter"),
            holder(5000, 5000, "node"),
            holder(5000, 7000, "nginx"),
        ]);
        assert_eq!(
            both_readings("5000", &node, &mut ports).as_deref(),
            Some("5000 is PID 5000 (node); port 5000 is :5000, held by ControlCenter (PID 671), nginx (PID 7000): proc on :5000")
        );
    }

    #[test]
    fn a_number_with_one_reading_gets_no_note() {
        let node = process(5000, "node");
        // the PID holds its own port: both readings are the one process
        let mut ports = reading_of(vec![holder(5000, 5000, "node")]);
        assert_eq!(both_readings("5000", &node, &mut ports), None);
        // nothing listens on the port, or proc can't see who does
        let mut ports = PortReading::with(vec![], |_| Some(Unseen::OtherUser));
        assert_eq!(both_readings("5000", &node, &mut ports), None);
        // the table could not be read: no note, and never an error
        let mut ports = PortReading::failing();
        assert_eq!(both_readings("5000", &node, &mut ports), None);
        assert_eq!(ports.reads(), 1);
    }

    #[test]
    fn only_a_number_that_found_its_own_pid_is_read_as_a_port() {
        let mut ports = reading_of(vec![holder(5000, 671, "ControlCenter")]);
        // a number above 65535 is no port, a name and `:5000` are one reading,
        // and a number that found another PID is not this process's
        let big = process(70000, "node");
        assert_eq!(both_readings("70000", &big, &mut ports), None);
        let node = process(5000, "node");
        assert_eq!(both_readings("node", &node, &mut ports), None);
        assert_eq!(both_readings(":5000", &node, &mut ports), None);
        assert_eq!(both_readings("4000", &node, &mut ports), None);
        assert_eq!(ports.reads(), 0);
    }

    #[test]
    fn a_preview_reads_the_table_once_for_every_number_it_shows() {
        let shown = [process(5000, "node"), process(6000, "deno")];
        let mut ports = reading_of(vec![
            holder(5000, 671, "ControlCenter"),
            holder(6000, 7, "nginx"),
        ]);
        let notes = reading_notes(
            &names(&["5000", "node", "6000", ":3000"]),
            &shown,
            &mut ports,
        );
        assert_eq!(
            notes,
            [
                "5000 is PID 5000 (node); port 5000 is :5000, held by ControlCenter (PID 671): proc on :5000",
                "6000 is PID 6000 (deno); port 6000 is :6000, held by nginx (PID 7): proc on :6000"
            ]
        );
        assert_eq!(ports.reads(), 1);
        // names and ports, and a number that found nothing: no read at all
        let mut ports = reading_of(vec![holder(5000, 671, "ControlCenter")]);
        let notes = reading_notes(&names(&["node", ":5000", "4000"]), &shown, &mut ports);
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(ports.reads(), 0);
    }

    #[test]
    fn a_miss_gets_a_hint_only_when_it_is_one_the_reading_can_back() {
        let mut ports = reading_of(vec![]);
        let gone = ProcError::ProcessNotFound("3000".to_string());
        assert!(miss_hint("3000", &gone, &mut ports).is_some());
        // an empty port was found empty by the lookup itself: no second read
        let empty = ProcError::PortNotFound(3000);
        assert_eq!(
            miss_hint(":3000", &empty, &mut ports).as_deref(),
            Some("nothing listens on port 3000")
        );
        let before = ports.reads();
        // proc can't see the port's holder, left a name out, or a holder ended
        // between two lookups: each says what it is already, and gets no hint
        let unseen = ProcError::PortUnseen(crate::core::UnseenPort {
            port: 3000,
            why: crate::core::Unseen::OtherUser,
        });
        assert_eq!(miss_hint(":3000", &unseen, &mut ports), None);
        let left_out = ProcError::AncestorsOnly {
            name: "3000".to_string(),
            ancestors: vec![],
        };
        assert_eq!(miss_hint("3000", &left_out, &mut ports), None);
        assert_eq!(
            miss_hint(":3000", &ProcError::ProcessGone(7), &mut ports),
            None
        );
        assert_eq!(ports.reads(), before);
    }

    #[test]
    fn typed_verb_is_the_first_word_that_is_no_flag() {
        assert_eq!(typed_verb(&names(&["ps", "aux"])), "ps");
        assert_eq!(typed_verb(&names(&["l", "aux"])), "l");
        assert_eq!(typed_verb(&names(&["--json", "list", "aux"])), "list");
        // no word at all: the program's own name, as `action_name` says it
        assert_eq!(typed_verb(&names(&["-j"])), "proc");
        assert_eq!(typed_verb(&[]), "proc");
    }

    #[test]
    fn name_hint_covers_each_ps_word() {
        for name in ["aux", "ax", "axu", "auxf", "auxww"] {
            for verb in ["ps", "list", "l"] {
                assert_eq!(
                    name_hint(name, verb),
                    Some(format!(
                        "'{name}' is read as a name; proc {verb} already lists every process, like ps {name}"
                    ))
                );
            }
            // `by` lists nothing but what matches: proc list is the one that does
            assert_eq!(
                name_hint(name, "by"),
                Some(format!(
                    "'{name}' is read as a name; proc list lists every process, like ps {name}"
                ))
            );
        }
        // a name that is no spelling of ps: no hint
        assert_eq!(name_hint("node", "ps"), None);
        assert_eq!(name_hint("AUXX", "ps"), None);
    }

    #[test]
    fn value_note_only_for_digits_and_a_missing_path() {
        let note = "-p is --path, an executable path; PID 3000 is proc info 3000";
        // a number that is no path here, for both spellings of the command
        assert_eq!(value_note("list", "-p", "3000").as_deref(), Some(note));
        assert_eq!(value_note("ps", "-p", "3000").as_deref(), Some(note));
        // not a number: a path as it was meant
        assert_eq!(value_note("list", "-p", "/usr/bin"), None);
        assert_eq!(value_note("list", "-p", "30a0"), None);
        assert_eq!(value_note("list", "-p", ""), None);
        // another flag, or another command
        assert_eq!(value_note("list", "-i", "3000"), None);
        assert_eq!(value_note("kill", "-p", "3000"), None);
        // a number that is a directory here is a path as it was meant: the
        // integration test of `list -p` runs it in a directory named 3000
    }

    #[test]
    fn a_short_flag_is_found_alone_after_a_value_and_in_a_cluster() {
        let value = |args: &[&str], flag| short_value(&names(args), flag);
        // as its own word, joined to its value, with `=`, and in a cluster
        assert_eq!(value(&["-n", "2"], 'n').as_deref(), Some("2"));
        assert_eq!(value(&["-n2"], 'n').as_deref(), Some("2"));
        assert_eq!(value(&["-n=2"], 'n').as_deref(), Some("2"));
        assert_eq!(value(&["-vn", "2"], 'n').as_deref(), Some("2"));
        assert_eq!(value(&["-vn2"], 'n').as_deref(), Some("2"));
        // the first flag that takes a value ends its cluster: `-tn` is `-t n`
        assert_eq!(value(&["-tn", "2"], 'n'), None);
        // after `--` nothing is a flag, and a long flag is not the short one
        assert_eq!(value(&["--", "-n"], 'n'), None);
        assert_eq!(value(&["--interval", "2"], 'n'), None);
        assert_eq!(value(&["--", "-n", "2"], 'n'), None);
        // given with no value after it: the value is empty
        assert_eq!(value(&["-n"], 'n').as_deref(), Some(""));
        // a word that is the value of another flag is not a cluster
        assert_eq!(value(&["-t", "1", "-n", "2"], 'n').as_deref(), Some("2"));
        assert_eq!(value(&["-t", "1"], 'n'), None);
        assert_eq!(value(&[], 'n'), None);
        // a flag that takes no value is found the same way
        let given = |args: &[&str], flag| short_given(&names(args), flag);
        assert!(given(&["-l"], 'l'));
        assert!(given(&["-el"], 'l'));
        assert!(!given(&["-sl", "port"], 'l'));
        assert!(!given(&["--local"], 'l'));
        assert!(!given(&["--", "-l"], 'l'));
    }

    #[test]
    fn the_works_constructor_says_the_row_works() {
        fn says(_: &Context) -> String {
            "note".to_string()
        }
        let row = works(Typed::Name("aux"), "ps aux", says);
        assert_eq!(row.answer, Answer::Works);
        assert_eq!(row.from, "ps aux");
        assert_eq!(row.typed, Typed::Name("aux"));
        assert_eq!((row.says)(&Context::after(&[])), "note");
    }

    #[test]
    fn each_spelling_of_ps_is_a_row_that_works() {
        for name in ["aux", "ax", "axu", "auxf", "auxww"] {
            let found = GUESSES.iter().find(|g| g.typed == Typed::Name(name));
            assert!(found.is_some(), "no row for {name}");
            let row = found.unwrap();
            assert_eq!(row.answer, Answer::Works, "{name}");
            assert_eq!(row.from, format!("ps {name}"));
        }
    }

    #[test]
    fn only_kill_names_kill() {
        for value in ["KILL", "kill", "Kill", "SIGKILL", "sigkill", "9"] {
            assert!(names_kill(value), "{value}");
        }
        for value in ["TERM", "15", "SIGSIGKILL", "SIG", "KILL9", "09", "", "HUP"] {
            assert!(!names_kill(value), "{value:?}");
        }
    }

    #[test]
    fn the_refusal_names_the_targets_and_the_value_as_typed() {
        let targets = [
            "node".to_string(),
            "my app".to_string(),
            ":3000".to_string(),
        ];
        let term = "proc kill always sends KILL; TERM is proc stop node 'my app' :3000 \
                    (or proc kill node 'my app' :3000 --graceful)";
        assert_eq!(signal_refusal("TERM", &targets), term);
        // every spelling of TERM, said as it was typed
        for value in ["term", "SIGTERM", "sigterm", "15"] {
            let said = signal_refusal(value, &targets);
            assert!(
                said.contains(&format!("; {value} is proc stop node")),
                "{said}"
            );
        }
        // what stop does not take gets no spelling of it: numbers it refuses
        // (0 and 09 on every system), unknown names, nothing at all
        for value in ["0", "10", "09", "FOO", ""] {
            assert_eq!(
                signal_refusal(value, &targets[..1]),
                "proc kill always sends KILL",
                "{value:?}"
            );
        }
    }

    /// The refusal reads the one signal table: STOP is freeze and CONT is thaw,
    /// as `kill -s` says. Any other signal names no command: `proc stop -S`
    /// would send KILL after its timeout, to a process that was only to reload
    /// or pause
    #[test]
    fn the_refusal_answers_through_the_signal_table() {
        let node = ["node".to_string(), "my app".to_string()];
        for value in ["STOP", "stop", "SIGSTOP"] {
            assert_eq!(
                signal_refusal(value, &node),
                "proc kill always sends KILL; pausing is freeze: proc freeze node 'my app' \
                 (proc thaw node 'my app' resumes)",
                "{value}"
            );
        }
        for value in ["CONT", "sigcont"] {
            assert_eq!(
                signal_refusal(value, &node),
                "proc kill always sends KILL; resuming is thaw: proc thaw node 'my app'",
                "{value}"
            );
        }
        // a pause or a resume with nothing to name says no more than the fact
        for value in ["STOP", "CONT"] {
            assert_eq!(signal_refusal(value, &[]), "proc kill always sends KILL");
        }
        // every other signal: the fact and nothing else, on every system
        for value in [
            "HUP", "sigusr1", "1", "2", "3", "6", "INT", "-TERM", "-STOP", "FOO",
        ] {
            assert_eq!(
                signal_refusal(value, &node),
                "proc kill always sends KILL",
                "{value}"
            );
        }
    }

    /// A flag the entry does not know is found wherever it was typed: before
    /// the matched flag or after it; `--flag=value` is the flag
    #[test]
    fn an_unknown_flag_is_found_before_and_after_the_matched_one() {
        let (before, args) = (names(&["-HUP"]), names(&["1234"]));
        let context = Context {
            args: &args,
            before: &before,
            cmd: "kill",
        };
        assert!(has_other_flag(&context, &[]));
        assert!(!has_other_flag(&context, &["-HUP"]));
        let args = names(&["1234", "--yes"]);
        let context = Context {
            args: &args,
            before: &[],
            cmd: "kill",
        };
        assert!(has_other_flag(&context, &["-y"]));
        assert!(!has_other_flag(&context, &["--yes"]));
        let args = names(&["3000", "--method=udp"]);
        let context = Context::after(&args);
        assert!(has_other_flag(&context, &[]));
        assert!(!has_other_flag(&context, &["--method"]));
        // a short flag is no `--flag=value`
        let args = names(&["-n=1"]);
        assert!(has_other_flag(&Context::after(&args), &["-n"]));
    }

    #[test]
    fn a_spelling_that_runs_says_so_and_no_other_flag_does() {
        let nine = ["9".to_string()];
        let kill = ["KILL".to_string()];
        assert_eq!(
            works_note("kill", "-9", &[]),
            "proc kill always sends KILL (signal 9); -9 changes nothing"
        );
        assert_eq!(
            works_note("kill", "--signal", &nine),
            "signal 9 is KILL, which proc kill always sends"
        );
        assert_eq!(
            works_note("kill", "--signal", &kill),
            "proc kill always sends KILL; --signal KILL changes nothing"
        );
        // a flag whose row teaches, a flag with no row, another command
        assert_eq!(works_note("kill", "-KILL", &[]), "");
        assert_eq!(works_note("kill", "--graceful", &[]), "");
        assert_eq!(works_note("stop", "-9", &[]), "");
    }

    #[test]
    fn stop_signal_names_the_signal_of_a_shared_number_and_only_that() {
        for (number, name) in [
            ("1", "HUP"),
            ("2", "INT"),
            ("3", "QUIT"),
            ("6", "ABRT"),
            ("9", "KILL"),
            ("15", "TERM"),
        ] {
            let value = [number.to_string()];
            assert_eq!(
                works_note("stop", "--signal", &value),
                format!("signal {number} is {name}; proc writes it --signal {name}")
            );
        }
        // a name needs no note; nor does a number stop refuses or no value
        for value in ["KILL", "sigterm", "10", "09", ""] {
            let value = [value.to_string()];
            assert_eq!(works_note("stop", "--signal", &value), "", "{value:?}");
        }
        assert_eq!(works_note("stop", "--signal", &[]), "");
    }

    #[test]
    fn a_row_that_works_is_no_tip_for_the_line_around_it() {
        assert!(flag_row("kill", "-9").is_none());
        assert!(flag_row("kill", "--signal").is_none());
        assert!(flag_row("stop", "--signal").is_none());
        assert!(flag_row("kill", "-KILL").is_some());
    }

    #[test]
    fn a_short_cluster_reads_as_its_letters() {
        let args = names(&["-fl", "-nP", "-ano", "-iTCP:3000", "--cmd", "-9"]);
        let at = |i: usize| Context::after(&args[i..=i]);
        for letter in ['f', 'l'] {
            assert!(at(0).short(letter), "-fl has {letter}");
        }
        for letter in ['n', 'P'] {
            assert!(at(1).short(letter), "-nP has {letter}");
        }
        for letter in ['a', 'n', 'o'] {
            assert!(at(2).short(letter), "-ano has {letter}");
        }
        assert!(!at(0).short('n'), "-fl has no n");
        // not clusters: an address, a long flag, a number
        assert!(!at(3).short('i') && !at(3).short('T'));
        assert!(!at(4).short('c') && !at(4).short('m'));
        assert!(!at(5).short('9'));
    }

    #[test]
    fn the_signal_table() {
        for token in ["KILL", "SIGKILL", "9", "kill", "-KILL", "-sigkill", "-9"] {
            assert_eq!(signal_reading(token), Some(SignalReading::Kill), "{token}");
        }
        for token in ["TERM", "SIGTERM", "15", "-TERM", "-15", "-sigterm"] {
            assert_eq!(signal_reading(token), Some(SignalReading::Term), "{token}");
        }
        for token in ["STOP", "SIGSTOP", "-STOP", "-sigstop"] {
            assert_eq!(signal_reading(token), Some(SignalReading::Stop), "{token}");
        }
        for token in ["CONT", "SIGCONT", "-CONT", "-sigcont"] {
            assert_eq!(signal_reading(token), Some(SignalReading::Cont), "{token}");
        }
        for token in [
            "HUP", "1", "USR1", "INT", "-HUP", "-1", "-USR1", "-INT", "", "-", "-s",
        ] {
            assert_eq!(signal_reading(token), None, "{token}");
        }
    }

    #[test]
    fn lsof_port_reads_the_i_address() {
        for address in [
            "TCP:3000",
            "tcp:3000",
            "6TCP:3000",
            "4tcp:3000",
            "TCP@127.0.0.1:3000",
            "@localhost:3000",
            ":3000",
            "6TCP@[::1]:3000",
        ] {
            assert_eq!(
                lsof_address(address).and_then(|a| a.port),
                Some(3000),
                "{address}"
            );
        }
        assert_eq!(lsof_address("TCP").map(|a| a.port), Some(None));
        assert_eq!(lsof_address("TCP:*"), None);
        assert_eq!(lsof_address("/etc/hosts"), None);
        // as written on a whole line
        for line in [
            names(&["-iTCP:3000"]),
            names(&["-i", "tcp:3000"]),
            names(&["-i6TCP:3000"]),
            names(&["-iTCP@127.0.0.1:3000"]),
            names(&["-i", ":3000"]),
            names(&["-ti:3000"]),
            names(&["-nP", "-iTCP:3000", "-sTCP:LISTEN"]),
        ] {
            assert_eq!(
                lsof(&Context::after(&line)),
                format!(
                    "what is on port 3000: proc on :3000{}",
                    if line[0] == "-ti:3000" {
                        " (the PIDs are in its --json)"
                    } else {
                        ""
                    }
                ),
                "{line:?}"
            );
        }
        // no port: the listening ports; with no TCP either, nothing
        let listening = "the listening TCP ports with their process: proc ports";
        assert_eq!(lsof(&Context::after(&names(&["-iTCP"]))), listening);
        assert_eq!(lsof(&Context::after(&names(&["-sTCP:LISTEN"]))), listening);
        assert_eq!(lsof(&Context::after(&names(&["-i"]))), "");
        assert_eq!(lsof(&Context::after(&names(&["-iUDP"]))), "");
    }

    #[test]
    fn lsof_and_fuser_read_a_file_word() {
        let tip = |f: fn(&Context) -> String, words: &[&str]| f(&Context::after(&names(words)));
        for file in ["/etc/hosts", "./app.log", "app.log", "."] {
            let said = format!("what has a file open: proc for {file}");
            assert_eq!(tip(lsof, &[file]), said, "lsof {file}");
            assert_eq!(tip(fuser, &[file]), said, "fuser {file}");
        }
        // fuser's port form is read first, and is no file
        assert_eq!(
            tip(fuser, &["3000/tcp"]),
            "what holds port 3000: proc on :3000"
        );
        // the value of a flag is no file
        assert_eq!(
            tip(lsof, &["-c", "node"]),
            "node with its open files and ports: proc info node"
        );
        assert_eq!(
            tip(lsof, &["-p", "1"]),
            "PID 1 with its open files and ports: proc info 1"
        );
        assert_eq!(
            tip(lsof, &["+D", "src"]),
            "what has a file open under a directory: proc for src --recursive"
        );
        // two files, a flag it cannot read, a number
        assert_eq!(tip(lsof, &["a.log", "b.log"]), "");
        assert_eq!(tip(lsof, &["-u", "dev", "a.log"]), "");
        assert_eq!(tip(lsof, &["3000"]), "");
        assert_eq!(tip(fuser, &["-k", "a.log"]), "");
        assert_eq!(tip(fuser, &["-m", "a.log"]), "");
        assert_eq!(
            tip(fuser, &["-v", "a.log"]),
            "what has a file open: proc for a.log"
        );
    }

    #[test]
    fn netstat_reads_its_letters() {
        let listening = "the listening TCP ports with their process: proc ports";
        let said = |words: &[&str]| listening_for(&names(words));
        for words in [
            &["-tlnp"][..],
            &["-an"],
            &["-ano"],
            &["-tulpne"],
            &["-p", "tcp"],
            &["-anv"],
            &["-anv", "-p", "tcp"],
        ] {
            assert_eq!(said(words), listening, "{words:?}");
        }
        for words in [
            &["-nr"][..],
            &["-rn"],
            &["-r"],
            &["-L"],
            &["-s"],
            &["-e"],
            &[],
        ] {
            assert_eq!(said(words), "", "{words:?}");
        }
    }

    fn listening_for(args: &[String]) -> String {
        listening(&Context::after(args))
    }

    #[test]
    fn a_name_killer_reads_the_signal_table() {
        for (tool, words, said) in [
            (
                "killall",
                &["-9", "node"][..],
                "every process named node, sent KILL like killall -9: proc kill node",
            ),
            (
                "pkill",
                &["-f", "-9", "node"],
                "node anywhere in the command line, sent KILL like pkill -f -9: proc kill node --cmd",
            ),
            (
                "pkill",
                &["-STOP", "node"],
                "pausing is freeze: proc freeze node (proc thaw node resumes)",
            ),
            ("killall", &["-SIGCONT", "node"], "resuming is thaw: proc thaw node"),
            (
                "killall",
                &["-i", "node"],
                "proc stop asks before it stops anything; -y skips the question: proc stop node",
            ),
            (
                "pkill",
                &["-15", "-f", "node"],
                "node anywhere in the command line, like pkill -f: proc stop node --cmd (proc kill node --cmd sends KILL)",
            ),
        ] {
            assert_eq!(says(tool, words), said, "{tool} {words:?}");
        }
        // lines it cannot read: a second signal, a signal with `-i`, STOP or
        // CONT matched on the whole command line, a flag of the other tool
        for (tool, words) in [
            ("killall", &["-9", "-STOP", "node"][..]),
            ("killall", &["-i", "-9", "node"]),
            ("pkill", &["-STOP", "-f", "node"]),
            ("pkill", &["-i", "node"]),
            ("killall", &["-HUP", "node"]),
        ] {
            assert_eq!(says(tool, words), "", "{tool} {words:?}");
        }
    }

    #[test]
    fn kill_reads_the_signal_of_s_and_of_the_flag() {
        let said = |before: &[&str], args: &[&str]| {
            let (before, args) = (names(before), names(args));
            let context = Context {
                args: &args,
                before: &before,
                cmd: "kill",
            };
            (kill_s(&context), kill_stop(&context), kill_cont(&context))
        };
        let (s, _, _) = said(&[], &["STOP", "1"]);
        assert_eq!(s, "pausing is freeze: proc freeze 1 (proc thaw 1 resumes)");
        // `-STOP 1`: the flag is the signal, and the words after it are targets
        let (_, stop, cont) = said(&[], &["1"]);
        assert_eq!(
            stop,
            "pausing is freeze: proc freeze 1 (proc thaw 1 resumes)"
        );
        assert_eq!(cont, "resuming is thaw: proc thaw 1");
        // the signal as typed, and the targets quoted as a shell needs them
        let (s, _, _) = said(&["my app"], &["sigterm", "1"]);
        assert_eq!(
            s,
            "proc kill always sends KILL; sigterm is proc stop 'my app' 1 (or proc kill 'my app' 1 --graceful)"
        );
        // a flag in the signal's place, an unnamed signal, no target
        assert_eq!(said(&["1"], &["-9"]).0, "");
        // a flag the entry knows in the signal's place is no signal either
        assert_eq!(said(&["1"], &["-y"]).0, "");
        assert_eq!(said(&[], &["HUP", "1"]).0, "");
        assert_eq!(said(&[], &["STOP"]).0, "");
        assert_eq!(said(&[], &[]).1, "");
        assert_eq!(said(&[], &[]).2, "");
    }

    #[test]
    fn ps_reads_o_ppid_with_the_pid_after_it_and_nothing_else() {
        let said = |before: &[&str], args: &[&str]| {
            let (before, args) = (names(before), names(args));
            ps_o_ppid(&Context {
                args: &args,
                before: &before,
                cmd: "ps",
            })
        };
        assert_eq!(
            said(&[], &["-p", "1"]),
            "the parent of PID 1: proc info 1 (the whole chain: proc why 1)"
        );
        assert_eq!(
            said(&[], &["-p", "1", "--json"]),
            "the parent of PID 1: proc info 1 (the whole chain: proc why 1)"
        );
        for (before, args) in [
            (&[][..], &[][..]),
            (&[], &["-p", "node"]),
            (&[], &["-q", "1"]),
            (&[], &["-p", "1", "-w"]),
            (&["-w"], &["-p", "1"]),
        ] {
            assert_eq!(said(before, args), "", "{before:?} {args:?}");
        }
    }

    #[test]
    fn lsof_reads_only_the_flags_it_knows() {
        let said = |words: &[&str]| lsof(&Context::after(&names(words)));
        for (words, tip) in [
            (
                &["+D", "src"][..],
                "what has a file open under a directory: proc for src --recursive",
            ),
            (
                &["+Dsrc"],
                "what has a file open under a directory: proc for src --recursive",
            ),
            (&["-p1"], "PID 1 with its open files and ports: proc info 1"),
            (
                &["-cnode"],
                "node with its open files and ports: proc info node",
            ),
            (
                &["-iUDP:53"],
                "what is on port 53: proc on :53; proc sees TCP ports only",
            ),
            (
                &["-iTCP@host"],
                "the listening TCP ports with their process: proc ports",
            ),
            (&["-iTCP@[::1]:3000"], "what is on port 3000: proc on :3000"),
            (
                &["-t", "app log"],
                "what has a file open: proc for 'app log' (the PIDs are in its --json)",
            ),
        ] {
            assert_eq!(said(words), tip, "{words:?}");
        }
        for words in [
            &["+D"][..],
            &["+D", "-n"],
            &["+x"],
            &["--json2"],
            &["-s"],
            &["-sUDP"],
            &["-z"],
            &["-p", "abc"],
            &["-c", "123"],
            &["-c", "/node/"],
            &["-iFOO"],
            &["-iTCP:70000"],
            &["-iTCP@[::1"],
            &["-iTCP@[::1]x"],
            &["-iTCP@host:3000junk"],
            &["-i", "/etc/hosts"],
            &["-i", "tcp:3000", "-p", "1"],
            &["-i", "tcp:3000", "app.log"],
            &["-p"],
            &["-c"],
        ] {
            assert_eq!(said(words), "", "{words:?}");
        }
    }

    #[test]
    fn netstat_takes_p_with_a_protocol_and_no_other_word() {
        let said = |words: &[&str]| listening_for(&names(words));
        let listening = "the listening TCP ports with their process: proc ports";
        assert_eq!(said(&["-p", "UDP6"]), listening);
        assert_eq!(said(&["-ln", "--json"]), listening);
        assert_eq!(said(&["-p", "icmp"]), "");
        assert_eq!(said(&["-tln", "sport"]), "");
        assert_eq!(said(&["--listening"]), "");
        assert_eq!(said(&["-lj"]), "");
    }
}
