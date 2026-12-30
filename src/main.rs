//! proc - Semantic Process Management CLI
//!
//! A semantic command-line tool for process management.

use clap::{CommandFactory, Parser};
use clap_complete::generate;
use colored::Colorize;
use proc_cli::cli::{completion_command, Cli, Commands};
use proc_cli::core::{
    deprecation_notices, parse_error_tip_here, plain_usage, several_names, typed_verb, typo_tip,
    validate_target_arg, PortReading, Process,
};
use proc_cli::error::{ExitCode, ProcError, REASON_INVALID_INPUT, REASON_SYSTEM_ERROR};
use proc_cli::ui::out;
use proc_cli::ui::print_note;
use proc_cli::{err_println, out_println};
use std::process;
use std::sync::OnceLock;

/// What a bare `proc` prints.
///
/// The full command list is a menu, not an orientation: it tells a newcomer
/// what exists without telling them how the tool thinks. The one thing worth
/// learning first is that a target is the same everywhere, so that is what
/// this leads with — and every line here is a command that runs as shown.
fn print_orientation() {
    out_println!(
        "{} {}",
        "proc".bold(),
        "— semantic process management".bright_black()
    );
    out_println!();
    out_println!(
        "  {}",
        "A target is the same everywhere: :port, PID, or name.".bright_black()
    );
    out_println!();
    for (cmd, what) in [
        ("proc on :3000", "what's on port 3000"),
        ("proc in .", "what's running in this directory"),
        ("proc by node", "processes named node"),
        ("proc kill :3000", "stop whatever holds the port"),
    ] {
        out_println!(
            "    {} {}",
            format!("{:<20}", cmd).cyan(),
            what.bright_black()
        );
    }
    out_println!();
    out_println!(
        "  {} {}",
        format!("{:<8}", "Common:").bright_black(),
        "on · in · by · ports · info · kill · stop · free · why".white()
    );
    out_println!();
    out_println!(
        "  {} {}  {}",
        format!("{:<20}", "proc --help").cyan(),
        "all 19 commands".bright_black(),
        "· https://proc-cli.com".bright_black()
    );
}

/// The word clap refused, from its message: the unknown flag, subcommand or
/// value. Only the message's first words count, so a value the user typed that
/// reads like another error says nothing.
fn extract_unknown_arg(msg: &str) -> Option<String> {
    let body = msg.strip_prefix("error: ").unwrap_or(msg);
    // clap's wording for each, and what follows the word
    for (lead, end) in [
        ("unexpected argument '", "'"),
        ("unrecognized subcommand '", "'"),
        ("invalid value '", "' for '"),
    ] {
        if let Some(rest) = body.strip_prefix(lead) {
            return rest.find(end).map(|at| rest[..at].to_string());
        }
    }
    None
}

/// The flags of a subcommand the unknown one is a real typo of, closest first
fn suggest_flag(unknown: &str, subcmd_name: &str) -> Vec<String> {
    let cmd = Cli::command();
    let Some(subcmd) = cmd.find_subcommand(subcmd_name) else {
        return Vec::new();
    };
    let flags: Vec<String> = subcmd
        .get_arguments()
        .filter(|arg| !arg.is_hide_set())
        .filter_map(|arg| arg.get_long())
        .map(|long| format!("--{long}"))
        .collect();
    typo_tip(unknown, &flags)
}

fn main() -> process::ExitCode {
    process::ExitCode::from(out::finish(run()))
}

/// Run the command and return its exit code. Writing goes through `out`, which
/// records a failed write instead of panicking; `main` folds that into the code.
fn run() -> u8 {
    // An argument that is not UTF-8 is invalid input, said before clap sees it:
    // clap's own message for it does not name the argument
    if let Some(arg) = first_non_utf8_arg() {
        return invalid_argument(&format!(
            "argument '{}' is not valid UTF-8; proc takes its arguments as UTF-8",
            proc_cli::core::escape_control(&arg)
        ));
    }

    // An empty argument names nothing, and every command used to read it as
    // something: `--in "$DIR"` with DIR unset as the current directory, `in ""`
    // and `for ""` too, `list ""` as a name no process has
    if let Some(what) = first_empty_arg() {
        return invalid_argument(&format!(
            "{} can't be empty: an empty value names no process, port, file or directory",
            proc_cli::core::escape_control(&what)
        ));
    }

    // A first argument that is a port reads as the port lookup. It is the one
    // rewrite of the line, made once, after the checks above (they read the
    // line as typed) and before every parse: `raw_args()` and both parses read
    // the rewritten line from here on.
    let line = REWRITTEN.get_or_init(|| rewrite_leading_port(typed_args()));

    let cli = match Cli::try_parse_from(line_for_clap(line)) {
        Ok(cli) => cli,
        Err(e) => {
            use clap::error::ErrorKind;

            // Let help/version pass through as-is
            if matches!(e.kind(), ErrorKind::DisplayHelp | ErrorKind::DisplayVersion) {
                // clap draws it, with its own colour rules; a write that fails
                // is recorded by `out`, never a panic
                out::through_stdout(|| e.print());
                return 0;
            }

            // clap's tips go: its own "to pass '--x' as a value" one misleads,
            // and its "a similar ... exists" ones become proc's suggestion
            let msg = newlines_written_out(e.to_string(), &raw_args());
            let parts = split_clap(&msg);

            let args = raw_args();
            let unknown = extract_unknown_arg(&msg);

            // A flag that is a real typo of one the command has
            let mut suggestion = Vec::new();
            if e.kind() == ErrorKind::UnknownArgument {
                let subcmd = args.iter().find(|a| !a.starts_with('-'));
                if let (Some(subcmd), Some(unknown)) = (subcmd, &unknown) {
                    suggestion = suggest_flag(unknown, subcmd);
                }
            }
            // a subcommand or value clap found close to the one typed, kept
            // only if it is a real typo of it
            let similar = best_first(&parts.similar, e.kind() == ErrorKind::InvalidSubcommand);
            if suggestion.is_empty() {
                suggestion = unknown
                    .as_deref()
                    .map_or_else(Vec::new, |word| typo_tip(word, &similar));
            }

            // The tip: the table of guesses first, then a did-you-mean for a
            // real typo. A word the table claims but can't read (`who am i`)
            // is `Some("")`: no tip, and no distance tip either. A number that
            // can be a port or a PID (`proc 3000`) names only the reading this
            // machine has; proc itself is not a process the user meant. The PID
            // is looked up as a target is (zombies included on macOS), so the
            // tip never names a PID `proc on` can't find
            let tip = parse_error_tip_here(
                &args,
                e.kind(),
                unknown.as_deref(),
                &mut PortReading::lazy(),
                |pid| pid != std::process::id() && matches!(Process::find_by_pid(pid), Ok(Some(_))),
            )
            .or_else(|| {
                (!suggestion.is_empty())
                    .then(|| format!("did you mean '{}'?", suggestion.join("' or '")))
            })
            .filter(|tip| !tip.is_empty());

            // Usage errors are invalid input, same as runtime validation errors
            let exit_code = ExitCode::InvalidInput as i32;

            // No target, but a filter: say that the filter does not select. A
            // tip from the table already read the line (`on -i :3000` is
            // `lsof -i :3000`), and takes the hint's place
            let hint = if tip.is_some() {
                None
            } else {
                missing_target_hint(&e, &msg).or_else(|| several_names_hint(&e))
            };

            if wants_json() {
                let mut error = parts.one_line();
                if let Some(ref tip) = tip {
                    error.push_str(&format!("\n  Try: {tip}"));
                }
                if let Some(ref hint) = hint {
                    error.push_str(&format!("\n  {hint}"));
                }
                print_json_error(
                    &error,
                    exit_code,
                    REASON_INVALID_INPUT,
                    None,
                    None,
                    None,
                    None,
                );
            } else {
                // the command's own Usage line; a top-level error has none
                err_println!("{}", parts.human(plain_usage(&action_name()).as_deref()));
                if let Some(tip) = tip {
                    err_println!("\n  tip: {tip}");
                }
                if let Some(hint) = hint {
                    err_println!("\n  tip: {hint}");
                }
            }

            return exit_code as u8;
        }
    };

    // What works but is deprecated: commas in targets, and the spellings the
    // next major release changes (`-n` of `watch` and `wait`, `watch -l`,
    // `ports -l`, `list -p`). Said once each, on stderr, in human output only, in one place:
    // the matches know which arguments are targets and whether `--json` was
    // given, and the line as read tells a short spelling from its long one. The
    // command line parsed above, so parsing it again for its matches cannot fail.
    for notice in Cli::command()
        .try_get_matches_from(line_for_clap(line))
        .ok()
        .map_or_else(Vec::new, |matches| deprecation_notices(&matches, line))
    {
        print_note(&notice);
    }

    let Some(command) = cli.command else {
        print_orientation();
        return 0;
    };

    let result = match command {
        Commands::On(cmd) => cmd.execute(),
        Commands::For(cmd) => cmd.execute(),
        Commands::By(cmd) => cmd.execute(),
        Commands::In(cmd) => cmd.execute(),
        Commands::List(cmd) => cmd.execute(),
        Commands::Info(cmd) => cmd.execute(),
        Commands::Ports(cmd) => cmd.execute(),
        Commands::Kill(cmd) => cmd.execute(),
        Commands::Stop(cmd) => cmd.execute(),
        Commands::Tree(cmd) => cmd.execute(),
        Commands::Watch(cmd) => cmd.execute(),
        Commands::Stuck(cmd) => cmd.execute(),
        Commands::Unstick(cmd) => cmd.execute(),
        Commands::Freeze(cmd) => cmd.execute(),
        Commands::Thaw(cmd) => cmd.execute(),
        Commands::Orphans(cmd) => cmd.execute(),
        Commands::Why(cmd) => cmd.execute(),
        Commands::Free(cmd) => cmd.execute(),
        Commands::Wait(cmd) => cmd.execute(),
        // Generated into a buffer first: the generators panic on a write error
        Commands::Completions { shell } => {
            let mut script = Vec::new();
            generate(shell, &mut completion_command(), "proc", &mut script);
            out::write_stdout(&script);
            Ok(())
        }
        Commands::Manpage { dir: None } => {
            let mut page = Vec::new();
            clap_mangen::Man::new(man_command())
                .render(&mut page)
                .map(|()| out::write_stdout(&page))
                .map_err(ProcError::from)
        }
        Commands::Manpage { dir: Some(dir) } => write_man_pages(&dir).map_err(|e| {
            ProcError::SystemError(format!(
                "can't write the man pages to {}: {e}",
                proc_cli::core::escape_control(&dir.display().to_string())
            ))
        }),
    };

    if let Err(e) = result {
        let exit_code = ExitCode::from(&e);

        // The command already printed its result; only the exit code is left
        if matches!(e, ProcError::Reported { .. }) {
            return exit_code as u8;
        }

        // If --json was requested, output error as JSON to stdout
        if wants_json() {
            let confirmation = match &e {
                ProcError::ConfirmationRequired {
                    processes,
                    not_found,
                    ..
                } => Some((processes.as_slice(), not_found.as_deref())),
                _ => None,
            };
            let ruled_out_by = e.ruled_out_by();
            print_json_error(
                &e.to_string(),
                exit_code as i32,
                // every error that reaches here has one (`Reported` returned above)
                e.reason().unwrap_or(REASON_SYSTEM_ERROR),
                confirmation,
                ruled_out_by.as_deref(),
                e.left_out(),
                e.not_found(),
            );
        } else {
            err_println!("{}", e);
        }

        return exit_code as u8;
    }

    0
}

/// The command the man pages describe. The title takes the version line alone,
/// not the --version text with its URL and licence lines. `help` gets no page:
/// it prints what `--help` does
fn man_command() -> clap::Command {
    let mut command = Cli::command()
        .version(env!("PROC_VERSION"))
        .disable_help_subcommand(true);
    command.build();
    command
}

/// `proc manpage --dir`: `proc.1`, and `proc-<command>.1` for each command
/// `proc --help` lists, each titled with proc's version
fn write_man_pages(dir: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let proc = man_command();
    let source = format!("proc {}", env!("PROC_VERSION"));
    clap_mangen::Man::new(proc.clone()).generate_to(dir)?;
    for command in proc.get_subcommands().filter(|c| !c.is_hide_set()) {
        clap_mangen::Man::new(command.clone())
            .source(source.clone())
            .generate_to(dir)?;
    }
    Ok(())
}

/// Print an error as the standard JSON error object on stdout.
///
/// `reason` says why, as a fixed word to branch on; every error printed here
/// has one.
///
/// `confirmation` is `Some((processes, not_found))` only for a missing `--yes`:
/// the object then also says `needs_confirmation`, lists what would have been
/// changed and, for a command that takes targets, the targets that were not found.
///
/// `ruled_out_by` is `Some` only for a target its guards ruled out: the flags
/// of those guards (`["--start-time"]`). `left_out` is `Some` only when every
/// match was a process proc runs under: those processes, `{"pid", "name"}`.
/// `not_found` is `Some` only when every target matched nothing: those
/// targets, as typed.
fn print_json_error(
    error: &str,
    exit_code: i32,
    reason: &str,
    confirmation: Option<(&[Process], Option<&[String]>)>,
    ruled_out_by: Option<&[&str]>,
    left_out: Option<&[proc_cli::core::Ancestor]>,
    not_found: Option<&[String]>,
) {
    let mut error_json = serde_json::json!({
        "action": action_name(),
        "success": false,
        "error": error,
        "exit_code": exit_code,
        "reason": reason
    });
    if let Some((processes, not_found)) = confirmation {
        error_json["needs_confirmation"] = serde_json::json!(true);
        error_json["processes"] = serde_json::json!(processes);
        if let Some(not_found) = not_found {
            error_json["not_found"] = serde_json::json!(not_found);
        }
    }
    if let Some(ruled_out_by) = ruled_out_by {
        error_json["ruled_out_by"] = serde_json::json!(ruled_out_by);
    }
    if let Some(left_out) = left_out {
        error_json["left_out"] = serde_json::json!(left_out);
    }
    if let Some(not_found) = not_found {
        error_json["not_found"] = serde_json::json!(not_found);
    }
    out_println!("{}", serde_json::to_string_pretty(&error_json).unwrap());
}

/// Canonical command name for the JSON `action` field, resolving aliases
/// (e.g. `proc k` → "kill"). Falls back to the raw argument, or "proc".
fn action_name() -> String {
    let arg = typed_verb(&raw_args());
    Cli::command()
        .find_subcommand(&arg)
        .map(|cmd| cmd.get_name().to_string())
        .unwrap_or(arg)
}

/// Check if --json or -j was passed in the command line arguments
fn wants_json() -> bool {
    raw_args()
        .into_iter()
        .take_while(|a| a != "--")
        .any(|a| is_json_flag(&a))
}

/// The command line after the rewrite of a leading port, once `run` has made
/// it. Before that, [`raw_args`] reads the line as typed.
static REWRITTEN: OnceLock<Vec<String>> = OnceLock::new();

/// The arguments after the program name, as typed, as text. A byte that is not
/// UTF-8 shows as U+FFFD. `std::env::args()` would panic on one; this never does.
fn typed_args() -> Vec<String> {
    std::env::args_os()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect()
}

/// The arguments after the program name, as text: the line proc reads, which
/// is the line as typed except for the rewrite of a leading port
fn raw_args() -> Vec<String> {
    REWRITTEN.get().cloned().unwrap_or_else(typed_args)
}

/// The line for clap's parse: the program name as typed, then the arguments
fn line_for_clap(args: &[String]) -> Vec<String> {
    let program = std::env::args_os()
        .next()
        .map(|arg| arg.to_string_lossy().into_owned())
        .unwrap_or_default();
    std::iter::once(program)
        .chain(args.iter().cloned())
        .collect()
}

/// `proc :3000` is `proc on :3000`: when the first argument is a port, `on` is
/// put in front of it. Only a first argument that validation takes and that
/// starts with `:` is read this way, so a refused value (`:99999`) stays what
/// clap says of it, and nothing later in the line is ever read as a command.
fn rewrite_leading_port(mut args: Vec<String>) -> Vec<String> {
    if args
        .first()
        .is_some_and(|first| first.starts_with(':') && validate_target_arg(first).is_ok())
    {
        args.insert(0, "on".to_string());
    }
    args
}

/// Report an argument proc refuses before clap reads the line: exit 4,
/// `invalid_input`
fn invalid_argument(message: &str) -> u8 {
    let exit_code = ExitCode::InvalidInput;
    if wants_json() {
        print_json_error(
            message,
            exit_code as i32,
            REASON_INVALID_INPUT,
            None,
            None,
            None,
            None,
        );
    } else {
        err_println!("error: {message}");
    }
    exit_code as u8
}

/// What the first empty argument was given for: the flag of a `--in=` form,
/// or "an argument" for an empty word (`""`). Run after the UTF-8 check.
fn first_empty_arg() -> Option<String> {
    raw_args().into_iter().find_map(|arg| {
        if arg.is_empty() {
            return Some("an argument".to_string());
        }
        arg.strip_suffix('=')
            .filter(|flag| flag.starts_with('-'))
            .map(str::to_string)
    })
}

/// The first argument that is not valid UTF-8, in lossy form
fn first_non_utf8_arg() -> Option<String> {
    std::env::args_os()
        .skip(1)
        .find(|arg| arg.to_str().is_none())
        .map(|arg| arg.to_string_lossy().into_owned())
}

/// clap's rendered error, in the parts proc uses. clap writes the message,
/// then, each after a blank line, its tips (`  tip: ...`), the `Usage:` block
/// and the `--help` pointer. A part starts only after a blank line, so a value
/// the user typed that holds `\nUsage:` or `\n  tip:` stays in the message.
struct ClapMessage<'a> {
    /// The message, as clap wrote it. The detail (the missing `<TARGET>...`,
    /// the `[possible values: ...]`) is on the lines after the first.
    message: Vec<&'a str>,
    /// What clap's "a similar ... exists" tips suggest
    similar: Vec<String>,
    /// The `Usage:` block and the `--help` pointer, as clap wrote them
    rest: Vec<&'a str>,
}

/// clap's message with a newline in a typed value written as `\n`. The message
/// is read line by line, so a typed newline would start a line of its own and
/// could pass for one of clap's (`Usage:`, `  tip:`). A newline is escaped only
/// inside the arguments typed (whole, or the value after `=`, with or without
/// the ESC clap drops), so clap's own line breaks stay.
fn newlines_written_out(mut msg: String, args: &[String]) -> String {
    let mut typed: Vec<String> = Vec::new();
    for arg in args.iter().filter(|arg| arg.contains('\n')) {
        let bare = arg.replace('\x1b', "");
        for word in [arg.as_str(), bare.as_str()] {
            typed.push(word.to_string());
            if let Some((_, value)) = word.split_once('=') {
                typed.push(value.to_string());
            }
        }
    }
    // longest first, so a value is not cut by a shorter piece of itself
    typed.sort_by_key(|word| std::cmp::Reverse(word.len()));
    for word in typed {
        msg = msg.replace(&word, &word.replace('\n', "\\n"));
    }
    msg
}

fn split_clap(msg: &str) -> ClapMessage<'_> {
    let mut parts = ClapMessage {
        message: Vec::new(),
        similar: Vec::new(),
        rest: Vec::new(),
    };
    let (mut after_blank, mut in_tips) = (false, false);
    for line in msg.lines() {
        let starts_part = after_blank || in_tips;
        after_blank = line.is_empty();
        if !parts.rest.is_empty()
            || starts_part
                && (line.starts_with("Usage:") || line.starts_with("For more information"))
        {
            parts.rest.push(line);
        } else if starts_part && line.starts_with("  tip: ") {
            in_tips = true;
            parts.similar.extend(similar_in(line));
        } else if !line.is_empty() && !in_tips {
            parts.message.push(line);
        }
    }
    parts
}

/// What clap's "a similar subcommand exists: 'kill'" or "some similar values
/// exist: 'a', 'b'" tip suggests; nothing for its other tips, or for one whose
/// list is not plain quoted names (text the user typed to look like a tip)
fn similar_in(tip: &str) -> Vec<String> {
    let list = tip
        .split_once(" similar ")
        .and_then(|(_, rest)| rest.split_once(" exist"))
        .and_then(|(_, rest)| rest.split_once(": "));
    let names = list.and_then(|(_, names)| {
        names
            .split(", ")
            .map(|name| {
                let name = name.strip_prefix('\'')?.strip_suffix('\'')?;
                let plain = !name.is_empty() && !name.contains(['\'', ' ']);
                plain.then(|| name.to_string())
            })
            .collect::<Option<Vec<_>>>()
    });
    names.unwrap_or_default()
}

/// clap's suggestions, closest first and at most three. clap lists the closest
/// last, and puts a subcommand's alias (`k`) beside it, so a subcommand is
/// named once, by its name.
fn best_first(similar: &[String], subcommands: bool) -> Vec<String> {
    let cli = Cli::command();
    let mut names: Vec<String> = Vec::new();
    for name in similar.iter().rev() {
        let name = match cli.find_subcommand(name) {
            Some(sub) if subcommands => sub.get_name().to_string(),
            _ => name.clone(),
        };
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names.truncate(3);
    names
}

impl ClapMessage<'_> {
    /// The message as one line for the JSON `error`: its lines joined with a
    /// space, without the `error: ` prefix
    fn one_line(&self) -> String {
        // clap drops an ESC from a value it echoes but passes the others
        // (`\r`, a C1 control): written out, as every typed word is
        let lines: Vec<std::borrow::Cow<'_, str>> = self
            .message
            .iter()
            .map(|line| line.trim())
            .map(|line| line.strip_prefix("error: ").unwrap_or(line))
            .map(proc_cli::core::escape_control)
            .collect();
        lines.join(" ")
    }

    /// clap's rendering without its tips. With `usage`, the command's own
    /// `Usage:` line takes the place of clap's, which clap writes around the
    /// flag its own tip picked.
    fn human(&self, usage: Option<&str>) -> String {
        let rest = match usage {
            // clap's usage block is the lines up to the blank one before its
            // `--help` pointer
            Some(usage) if self.rest.first().is_some_and(|l| l.starts_with("Usage:")) => {
                let end = self.rest.iter().position(|l| l.is_empty());
                let pointer = &self.rest[end.unwrap_or(self.rest.len())..];
                [vec![usage], pointer.to_vec()].concat().join("\n")
            }
            _ => self.rest.join("\n"),
        };
        // the message, then the usage block after a blank line (clap gives
        // every error one, so it is only left out if it is ever missing)
        // each message line holds what the person typed (see `one_line`)
        let message: Vec<std::borrow::Cow<'_, str>> = self
            .message
            .iter()
            .map(|line| proc_cli::core::escape_control(line))
            .collect();
        [message.join("\n"), rest]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join("\n\n")
    }
}

/// The `--by` or `--in` flag given on the command line, if any (`-b`, `-i`,
/// their `=` forms and short-flag clusters count)
fn filter_flag_given() -> Option<&'static str> {
    for arg in raw_args().iter().take_while(|a| *a != "--") {
        if arg == "--by" || arg.starts_with("--by=") {
            return Some("--by");
        }
        if arg == "--in" || arg.starts_with("--in=") {
            return Some("--in");
        }
        let Some(cluster) = arg.strip_prefix('-').filter(|c| !c.starts_with('-')) else {
            continue;
        };
        for c in cluster.chars() {
            match c {
                'b' => return Some("--by"),
                'i' => return Some("--in"),
                'd' | 'l' | 'n' | 'p' | 'r' | 's' | 'S' | 't' => break,
                _ => {}
            }
        }
    }
    None
}

/// What to add when a command that needs targets got a filter but no target:
/// the filter narrows the targets, it does not pick them.
fn missing_target_hint(e: &clap::Error, msg: &str) -> Option<String> {
    if e.kind() != clap::error::ErrorKind::MissingRequiredArgument || !msg.contains("<TARGET>") {
        return None;
    }
    let flag = filter_flag_given()?;
    Some(format!(
        "{} needs at least one target; {flag} filters the targets, it doesn't select them",
        action_name()
    ))
}

/// What to add when `by` got a second name: `list` takes several
/// ([`several_names`] words it, and checks that `list` reads the line)
fn several_names_hint(e: &clap::Error) -> Option<String> {
    use clap::error::ContextKind;
    if e.kind() != clap::error::ErrorKind::UnknownArgument || action_name() != "by" {
        return None;
    }
    // clap names the refused word for every unexpected argument
    let word = e
        .get(ContextKind::InvalidArg)
        .map(ToString::to_string)
        .unwrap_or_default();
    several_names(&raw_args(), &word)
}

/// Matches `--json`, `-j`, and short-flag clusters such as `-yj`.
///
/// Scanning a cluster stops at the first short flag that takes a value,
/// because everything after it is that flag's value (`-bj` is `--by j`).
fn is_json_flag(arg: &str) -> bool {
    if arg == "--json" {
        return true;
    }
    let Some(cluster) = arg.strip_prefix('-') else {
        return false;
    };
    if cluster.starts_with('-') {
        return false;
    }
    for c in cluster.chars() {
        match c {
            'j' => return true,
            'b' | 'd' | 'i' | 'l' | 'n' | 'p' | 'r' | 's' | 'S' | 't' => return false,
            _ => {}
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::rewrite_leading_port;

    fn line(args: &[&str]) -> Vec<String> {
        args.iter().map(|arg| arg.to_string()).collect()
    }

    #[test]
    fn a_first_argument_that_is_a_port_gets_on_in_front() {
        for (typed, read) in [
            (&[":3000"][..], &["on", ":3000"][..]),
            (&[":3000", ":8080"], &["on", ":3000", ":8080"]),
            (&[":3000", "--json"], &["on", ":3000", "--json"]),
            (&[":3000", "kill"], &["on", ":3000", "kill"]),
            (&[":3000,:8080"], &["on", ":3000,:8080"]),
            (&[":1"], &["on", ":1"]),
            (&[":65535"], &["on", ":65535"]),
        ] {
            assert_eq!(rewrite_leading_port(line(typed)), line(read), "{typed:?}");
        }
    }

    #[test]
    fn nothing_else_is_rewritten() {
        for typed in [
            &[][..],
            &[":99999"],
            &[":0"],
            &[":abc"],
            &[":"],
            &[":", "3000"],
            &["3000"],
            &["node"],
            &["on", ":3000"],
            &["kill", ":3000", "--dry-run"],
            &["--json", ":3000"],
            &["-j", ":3000"],
            &["--", ":3000"],
        ] {
            assert_eq!(rewrite_leading_port(line(typed)), line(typed), "{typed:?}");
        }
    }
}
