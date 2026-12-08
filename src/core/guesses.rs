//! What proc says when someone types a spelling from another tool, or a typo
//!
//! A guess can change what proc *says*, never what it *does* and never which
//! processes a target selects. This module holds the table of guesses
//! ([`GUESSES`]), the shape of a word as a target ([`shape_of`]), the gate that
//! lets only a real typo ([`typo_tip`]) become a "did you mean", and the plain
//! `Usage:` line of a command ([`plain_usage`]).

use crate::cli::Cli;
use crate::core::target::shell_word;
use clap::error::ErrorKind;
use clap::CommandFactory;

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

/// The raw tokens after the matched one, as the user typed them
#[derive(Debug, Clone, Copy)]
pub struct Context<'a> {
    /// The tokens, as typed
    pub args: &'a [String],
}

impl Context<'_> {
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

    /// Whether the flag was typed, exactly as given
    pub fn has(&self, flag: &str) -> bool {
        self.args.iter().any(|arg| arg == flag)
    }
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
    // Bare forms
    teaches(Typed::Bare(Shape::Number), "proc 3000", lookup),
    teaches(Typed::Bare(Shape::Name), "proc node", lookup),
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
/// `--json` and `--dry-run`: a flag this tip cannot read changes what the line
/// meant, so the tip says nothing
fn has_other_flag(context: &Context, known: &[&str]) -> bool {
    context
        .args
        .iter()
        .any(|arg| arg.starts_with('-') && !known.contains(&arg.as_str()) && !is_proc_flag(arg))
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
            format!(
                "what is on port {port}: proc on :{port}{}",
                tcp_only(context)
            )
        }
        Some(Reading::Number(n)) if n <= 65535 => {
            format!("port {n}: proc on :{n}; PID {n}: proc on {n}")
        }
        Some(Reading::Number(n)) => format!("PID {n}: proc on {n}"),
        Some(Reading::Name(name)) => {
            let name = shell_word(name);
            format!("processes named {name}: proc by {name}")
        }
        None => String::new(),
    }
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

/// `fuser 3000/tcp`, `fuser -k 3000/tcp`
fn fuser(context: &Context) -> String {
    let Some(port) = context.port() else {
        return String::new();
    };
    let tcp_only = tcp_only(context);
    if context.has("-k") {
        format!("what holds port {port}, killed and checked free: proc free :{port}{tcp_only}")
    } else {
        format!("what holds port {port}: proc on :{port}{tcp_only}")
    }
}

/// `kill-port 3000 4000`, `kill-port 3000 --method udp`
fn kill_port(context: &Context) -> String {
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

/// A name and TERM: `proc stop`, and `proc kill` for KILL. A flag the tip
/// cannot read (a signal, `-u root`) leaves the line without a tip
fn send_term(context: &Context, tool: &str, takes_f: bool) -> String {
    let known: &[&str] = if takes_f { &["-f"] } else { &[] };
    let Some(name) = context.name().filter(|_| !has_other_flag(context, known)) else {
        return String::new();
    };
    let name = shell_word(name);
    if context.has("-f") {
        format!("{name} anywhere in the command line, like {tool} -f: proc stop {name} --cmd (proc kill {name} --cmd sends KILL)")
    } else {
        format!("every process named {name}, sent TERM like {tool}: proc stop {name} (proc kill {name} sends KILL)")
    }
}

/// `pgrep node`, `pgrep -f node`, `pgrep -l node`
fn pgrep(context: &Context) -> String {
    let Some(name) = context
        .name()
        .filter(|_| !has_other_flag(context, &["-f", "-l"]))
    else {
        return String::new();
    };
    let name = shell_word(name);
    if context.has("-f") {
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

/// `lsof -i :3000`, `lsof -t -i :3000`, `lsof -p 1`
fn lsof(context: &Context) -> String {
    if context.has("-p") {
        if let Some(pid) = context.pid() {
            return format!("PID {pid} with its open files and ports: proc info {pid}");
        }
    }
    let Some(port) = context.port() else {
        return String::new();
    };
    let pids = if context.has("-t") {
        " (the PIDs are in its --json)"
    } else {
        ""
    };
    format!(
        "what is on port {port}: proc on :{port}{pids}{}",
        tcp_only(context)
    )
}

/// `netstat -tlnp`, `ss -tlnp`
fn listening(_context: &Context) -> String {
    "the listening TCP ports with their process: proc ports".to_string()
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
    let word = typed.trim_start_matches('-');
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
/// Three lines have a row: an unknown verb (`lsof -i :3000`) or a lone bare
/// word (`proc 3000`, `proc node`), a positional the command does not take
/// (`ports 3000`), and a command's alias with no target (`i`). A claimed verb
/// whose row has no reading for the line, bare or with words it can't read,
/// answers `Some("")`: the table claimed the word, so no distance tip follows
/// (`who` is not a typo of `why`) and the caller prints no tip. The exception
/// is the typos the spec keeps ([`KEPT_TYPOS`]): bare `port` answers `None`.
pub fn parse_error_tip(args: &[String], kind: ErrorKind, unknown: Option<&str>) -> Option<String> {
    match kind {
        ErrorKind::InvalidSubcommand => verb_tip(args, unknown?),
        ErrorKind::UnknownArgument => extra_tip(args, unknown?),
        ErrorKind::MissingRequiredArgument => no_target_tip(args),
        _ => None,
    }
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
    let row = GUESSES
        .iter()
        .find(|guess| matches!(guess.typed, Typed::Verb(name) if name == verb));
    if let Some(row) = row {
        let tip = (row.says)(&Context { args: after });
        if !tip.is_empty() {
            return Some(tip);
        }
        // The table claimed the verb and has no reading for the line: no tip,
        // and no distance tip either (`who am i`, bare `who`, bare `pkill`).
        // Only the typos the spec keeps fall through to the gate, typed alone
        let alone = after.iter().all(|arg| is_proc_flag(arg));
        return if alone && KEPT_TYPOS.contains(&verb) {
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
    Some((row.says)(&Context { args: &args[at..] }))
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
    Some((row.says)(&Context { args: &args[at..] }))
}

/// A command's alias typed with no target: `proc i`
fn no_target_tip(args: &[String]) -> Option<String> {
    let at = args.iter().position(|arg| !arg.starts_with('-'))?;
    let row = GUESSES
        .iter()
        .find(|guess| matches!(guess.typed, Typed::NoTarget { alias } if alias == args[at]))?;
    Some((row.says)(&Context {
        args: &args[at + 1..],
    }))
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
        let context = Context { args: &args };
        assert_eq!(context.port(), Some(3000));
        assert_eq!(context.pid(), Some(1234));
        assert_eq!(context.name(), Some("node"));
        assert!(context.has("--json"));
        assert!(!context.has("--yes"));

        let args = names(&["tcp:8080", "99999999"]);
        let context = Context { args: &args };
        assert_eq!(context.port(), Some(8080));
        assert_eq!(context.pid(), Some(99_999_999));

        let args = names(&["-x"]);
        let context = Context { args: &args };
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
        (row.says)(&Context { args: &args })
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
        // a signal or a user filter is a different line: no tip
        assert_eq!(says("pkill", &["-9", "node"]), "");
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
        assert_eq!((row.says)(&Context { args: &[] }), "");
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
    fn no_verb_of_the_table_is_a_command() {
        let cli = Cli::command();
        for guess in GUESSES {
            if let Typed::Verb(verb) = guess.typed {
                assert!(cli.find_subcommand(verb).is_none(), "{verb}");
            }
        }
    }
}
