//! What proc says when someone types a spelling from another tool, or a typo
//!
//! A guess can change what proc *says*, never what it *does* and never which
//! processes a target selects. This module holds the table of guesses
//! ([`GUESSES`]), the shape of a word as a target ([`shape_of`]), the gate that
//! lets only a real typo ([`typo_tip`]) become a "did you mean", and the plain
//! `Usage:` line of a command ([`plain_usage`]).

use crate::cli::Cli;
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

/// Every guess proc answers, one row each
pub const GUESSES: &[Guess] = &[];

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
/// table has no row for it (the distance gate speaks then)
pub fn parse_error_tip(
    _args: &[String],
    _kind: ErrorKind,
    _unknown: Option<&str>,
) -> Option<String> {
    None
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

    #[test]
    fn the_table_starts_empty_and_says_nothing_yet() {
        assert!(GUESSES.is_empty());
        let args = names(&["x"]);
        assert_eq!(
            parse_error_tip(&args, ErrorKind::UnknownArgument, Some("--x")),
            None
        );
    }
}
