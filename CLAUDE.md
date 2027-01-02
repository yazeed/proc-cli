# CLAUDE.md

Project-specific instructions for Claude Code.

## Working Style

**Always ask before committing.** Show the diff or summary and wait for explicit approval before running `git commit`.

**Always ask before pushing.** Never run `git push` or `git push --tags` without explicit user approval. This applies to every push — main branch, tags, all of it.

**Always ask before tagging.** Never run `git tag` without explicit user approval. Tags trigger CI releases to crates.io, npm, Homebrew, Scoop, and Docker — they cannot be easily undone.

**Ask before destructive actions.** This includes `git checkout`, `git reset`, file deletions, or anything that can't be easily undone.

**Show work before publishing.** Before running release workflows, publishing to package managers, or pushing tags, summarize what will happen and wait for approval.

**ALWAYS follow the RELEASE.md checklist for every version.** No exceptions — not for patch versions, not for "trivial" fixes. Every release must complete all steps: pre-release checks (fmt, clippy, test, build, update, audit), manual testing, version bumps, documentation review. Run the checklist, show the results, then ask for approval to commit/push/tag.

## Project Overview

proc-cli is a semantic CLI tool for process management written in Rust. Its command is `proc`. It provides a unified interface for process and port operations across macOS, Linux, Windows, FreeBSD and NetBSD.

**Tagline (use exactly):** "Semantic CLI tool for process management. Target by port, PID, name or path."

**Name and command:** the project is named **proc-cli**; `proc` is its command. Choose by what the word refers to:
- **The name: proc-cli.** Titles and headings, the site's name, "proc-cli is…", "install proc-cli", "proc-cli 2.5.0", and the program as the subject of a sentence ("proc-cli asks before it changes anything", "proc-cli's JSON").
- **The command: `proc`, in code formatting.** What someone types, or a command line: `proc kill :3000`, "run `proc` with `sudo`", "`proc` alone prints the help". The wordmark `❯proc` on the website is a prompt and the command, so it stays.
- **What the program prints stays as printed.** Error messages, `--help` and other output are quoted exactly as written. The messages themselves say `proc` ("…but proc runs under it"): they are read by someone who just typed `proc`, so there it is the command, and they stay so. `--help` and the man page document the command, so they say `proc` too.
- **Package and image names stay as they are published:** proc-cli on crates.io, npm and PyPI, and the domain proc-cli.com; `proc` for the Homebrew formula and the `yazeed/proc` Docker image.

**Repository:** https://github.com/yazeed/proc-cli

## Architecture

```
src/
├── main.rs           # CLI entry point, routing, JSON errors, exit codes
├── cli.rs            # clap definitions (Cli, Commands)
├── test_support.rs   # Helpers shared by tests
├── lib.rs            # Library exports
├── error.rs          # Error types and exit codes
├── commands/         # One file per command
│   ├── mod.rs        # Exports all commands
│   ├── held.rs       # What on, info, for and why share: listening ports, connections, write_process_card
│   ├── kill.rs       # proc kill
│   ├── stop.rs       # proc stop (supports --signal)
│   ├── on.rs         # proc on (bidirectional port/process lookup)
│   ├── by.rs         # proc by (filter by name)
│   ├── find_in.rs    # proc in (filter by directory, named find_in to avoid Rust keyword)
│   ├── for_file.rs   # proc for (what has a file open)
│   ├── list.rs       # proc list
│   ├── info.rs       # proc info
│   ├── ports.rs      # proc ports
│   ├── tree.rs       # proc tree
│   ├── stuck.rs      # proc stuck
│   ├── unstick.rs    # proc unstick
│   ├── freeze.rs     # proc freeze (SIGSTOP)
│   ├── thaw.rs       # proc thaw (SIGCONT)
│   ├── orphans.rs    # proc orphans
│   ├── why.rs        # proc why (ancestry tracing)
│   ├── free.rs       # proc free (kill + verify port freed)
│   ├── wait.rs       # proc wait (block until exit)
│   └── watch.rs      # proc watch (real-time monitoring)
├── core/             # Shared logic
│   ├── mod.rs        # Exports
│   ├── apply.rs      # apply_to_each (run an action on each process)
│   ├── connections.rs # Connections to a listening port: counts, TCP states, peers (connections_for)
│   ├── filters.rs    # Shared filter utilities (resolve_in_dir)
│   ├── name_match.rs # How a name target and --by match a process (exact by default, --cmd for substring)
│   ├── target.rs     # Target parsing (:port, PID, name) and resolution
│   ├── process.rs    # Process operations
│   └── port.rs       # Port operations
└── ui/               # Output formatting
    ├── mod.rs
    ├── card.rs       # The process card on, info, for and why print (write_card)
    ├── format.rs     # Shared formatting (format_duration, truncate_*, colorize_status)
    ├── output.rs     # Printer, OutputFormat (Human/Json)
    └── table.rs      # The one process table and ports table (process_table, port_table)
```

## Code Style

### Command Pattern

Each command follows this structure:

```rust
//! `proc <cmd>` - Brief description
//!
//! Examples:
//!   proc cmd target          # What it does
//!   proc cmd :3000           # Port example
//!   proc cmd --flag          # Flag example

use crate::core::{flatten_targets, resolve_targets_excluding_self, NameMatch, ...};
use crate::error::{ProcError, Result};
use crate::ui::Printer;
use clap::Args;

/// Brief doc for --help
#[derive(Args, Debug)]
pub struct CmdCommand {
    /// Target(s): process name, PID, or :port (separate arguments for several)
    #[arg(required = true, num_args = 1.., value_parser = crate::core::validate_target_arg)]
    pub target: Vec<String>,

    /// Skip confirmation prompt
    #[arg(long, short = 'y')]
    pub yes: bool,

    /// Output as JSON
    #[arg(long, short = 'j')]
    pub json: bool,

    /// Show verbose output
    #[arg(long, short = 'v')]
    pub verbose: bool,

    /// Match names as a part of the name or command line
    #[arg(long)]
    pub cmd: bool,
}

impl CmdCommand {
    pub fn execute(&self) -> Result<()> {
        // 1. Setup printer
        let printer = Printer::from_flags(self.json, self.verbose);

        // 2. Flatten and resolve targets (see src/commands/kill.rs for the full version)
        let targets = flatten_targets(&self.target);
        let mode = NameMatch::from_flag(self.cmd);
        let resolved = resolve_targets_excluding_self(&targets, mode);

        // 3. Warn about not-found targets, and put them in the JSON results
        if let Some(warning) = resolved.warning() {
            printer.warning(&warning);
        }
        let printer = printer.with_not_found(&resolved.not_found);
        let processes = resolved.processes;

        // 4. Handle dry-run if applicable
        // 5. Confirm destructive actions: `if !printer.ask_confirm("cmd", &processes, self.yes)? { return Ok(()); }`
        // 6. Execute operation
        // 7. Print results

        Ok(())
    }
}
```

### Conventions

- **Unified targets**: `:port`, `PID`, `name` work everywhere
- **Multi-target**: Separate arguments (`:3000 :8080 node`); comma lists still work but are deprecated. Deduplicated by PID
- **Confirmation**: Destructive commands need `--yes` or an interactive yes. `--json` and a missing terminal are not consent: they exit 4 (`needs_confirmation`). `--dry-run` previews without `--yes`
- **Dry-run**: Destructive commands support `--dry-run`
- **JSON output**: All commands support `--json` for scripting
- **Short flags**: `-y` (yes), `-j` (json), `-v` (verbose)

### Shared Utilities

Use the shared modules instead of writing local helpers:

- **`crate::core::resolve_in_dir`** — resolves `--in` directory paths (handles `.`, relative, absolute)
- **`crate::ui::format_duration`** — formats seconds as human-readable duration
- **`crate::ui::truncate_string`** / **`truncate_path`** — truncates with `…`
- **`crate::ui::colorize_status`** — colors process status strings
- **`printer.ask_confirm(action, &processes, yes)`** — the confirmation prompt; errors with `ConfirmationRequired` where nobody can answer (`--json`, no terminal). It builds on `crate::ui::must_confirm`
- **`printer.print_confirmation(action, &processes)`** — only the display half (the `⚠` list), called by `ask_confirm`
- **`printer.with_not_found(&resolved.not_found)`** — makes the printer put `not_found` in the JSON it writes
- **`printer.with_processes(&processes)`** — gives the receipt the preview's list, so its JSON `processes` follow the preview's order (call it before `print_action_result`)
- **`crate::core::flatten_targets`** — splits target arguments (and deprecated comma lists) into one list
- **`crate::core::NameMatch`** — exact name by default, `--cmd` for a part of the name or command line
- **`crate::core::apply_to_each`** — runs an action on each process and returns `(succeeded, failed)`
- **`crate::ui::card::write_card`** — the process card; `on`, `info`, `for` and `why` all print it, so a new detail view uses it rather than its own labels
- **`crate::ui::table::process_table`** / **`port_table`** — the one table for every process list and for `ports`, with the shared columns and width policy
- **`crate::core::connections::connections_for`** — the connections to a listening port, for the card and for JSON
- **`printer.with_processes(&processes).print_action_result(action, &succeeded, &failed)`** — unified result summary for destructive commands

### Error Handling

Use `ProcError` variants from `src/error.rs`. Return `Result<()>` from execute methods.

## Building & Testing

```bash
cargo build              # Debug build
cargo build --release    # Release build
cargo test               # Run tests
cargo fmt                # Format code
cargo clippy             # Lint
```

Pre-commit hook runs `cargo fmt --check` automatically.

Every change to a command, flag, argument or output gets tests for its cases (targets, filters, JSON, bad input, pipes, no terminal), in the suite CONTRIBUTING.md's "What a change is tested for" names. CI enforces 100% line coverage and a test for every flag.

## Unreleased Work

Work is committed and pushed to `main` without a tag, and every change goes under `## [Unreleased]` in `CHANGELOG.md` in the same commit. Every place that describes proc-cli is updated with the change, so `main` describes the next release:

- `README.md` (also the Docker Hub page), `pkg/npm/README.md` (the npm page) and `pkg/pypi/README.md` (the PyPI page)
- `skills/proc-cli/` (`SKILL.md`, `reference.md`) and the `.claude-plugin/marketplace.json` and `skills/proc-cli/.claude-plugin/plugin.json` descriptions
- the website, `docs/`: `index.html`, `install.md`, `faq.md`, `skill.md`, `commands/` (`index.md` and each command's page), `_data/`, and the blog posts in `_posts/`, which stay true for the current release
- the Rust docs on docs.rs: `src/lib.rs` and the doc comments of public items
- `--help`, the man page and completions, which come from the doc comments in `src/cli.rs` and `src/commands/`

To find them, search for what the change makes untrue (the old flag, message, exit code or behaviour) across all of these, not only the file you changed. Examples and sample output use generic names (the user `dev`, `/Users/dev` or `/home/dev`, a project called `my-app`), never a real machine's user, paths or projects.

The skill is what agents act on, so it is held to the code, not only kept in step with it. A change to a command re-reads what `skills/proc-cli/SKILL.md`, `reference.md` and `evals/skill-evals.md` say about that command against the new code (read the code, or run it), and every release audits the whole skill claim by claim (RELEASE.md, step 4, "The skill's claims, checked against the code").

Nothing is tagged or version-bumped until the maintainer decides to ship; the release then turns `[Unreleased]` into the new version (see RELEASE.md).

### Writing the CHANGELOG

The CHANGELOG is read by someone who uses proc-cli, a person at a terminal or someone keeping a script or agent working, deciding whether to upgrade and what changes for them. It follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/): "Changelogs are for humans, not machines", a curated list of notable changes, never a commit log. Every entry is written for that reader:

- **Lead with what they get, in bold:** the command, flag, output, message, exit code or install command that is new or different, in their words. Then what they do with it, or what they must change.
- **Show it.** Write the command they would type (`proc by uv python`), the exact old and new output, the install line. Use generic names (`dev`, `my-app`).
- **Why, only as far as it helps them use it.** Leave out how the change came about: the investigation, the incident or case that prompted it, who reported it, what was measured on whose machine, internal file and function names, CI and review details.
- **Breaking changes say so** (**BREAKING**), with the old usage, what it does now and what to type instead. Deprecations say when the old form goes.
- **Changes that don't touch the program** (docs, the website, the roadmap, packaging, CI, tests) get one short line saying what the reader can now find or do, ending "Nothing changed in proc". If a reader has nothing to find or do, say it in a few words and stop.
- **Short.** One or two sentences for most entries; a longer one only for a change a reader must act on.

`tests/repo_hygiene.rs` reads `[Unreleased]` and every release down to its `OLDEST_REWRITTEN` and fails on words about how a change was made (Dependabot, runners, workflows, CI, pull requests, another repository's `owner/repo#123`). It can't judge tone; the rules above do. Move `OLDEST_REWRITTEN` down as older sections are rewritten.

Bad: "**Two roadmap candidates from one microphone prompt.** A prompt that named `uv` came from a headless Chrome further down that uv's tree…" (a story about how the idea arose). Good: "**The roadmap has two new ideas:** `proc info` showing which process a macOS permission prompt names, and `proc by` taking several names (`proc by uv python`). Nothing changed in proc".

## Nothing from a maintainer's machine

Nothing committed may come from the machine it was made on: user names, home and project folders (`/Users/<name>`, `/home/<name>`, `C:\Users\<name>`), the machine's name, its IP addresses, temp and session folders, other email addresses, keys and tokens, and the names of the maintainer's other projects, clients or employers. That covers code, tests and their captured output (`lsof`, `ps`, `fstat`), docs, examples, the CHANGELOG, commit messages and pull request text.

- **Use generic names:** the user `dev`, `/Users/dev`, `/home/dev`, a project `my-app`, the host `example.com`, and for IP addresses the documentation ranges `192.0.2.x`, `198.51.100.x` and `203.0.113.x`. Rewrite captured output to them, keeping each length where a test measures width.
- **The only personal details that belong** are the ones packaging requires: the maintainer's name and the one public contact address, `me@yazeed.com` (Cargo's `authors`, Debian's `Maintainer`, FreeBSD's `MAINTAINER`, the plugin's `author`).
- **Check before every commit and push:** `cargo test --test repo_hygiene`. It reads every tracked file and fails on a home folder outside a short list of generic names, an email address other than the contact address and example domains, a private IP address that isn't one of the existing examples, a machine name, or a temp or session folder. It can't know a maintainer's own names without leaking them, so each maintainer keeps those (other projects and clients, the machine's name and address), one per line, in the gitignored `.scratch/private-patterns.txt`, which the test reads when it is there. CI runs it too, without that file.
- **If something slips through,** replace it on `main`, and tell the maintainer: it stays in git history and in any release that shipped it, and only they can decide whether that history is rewritten.

## Releasing

**Releasing is automated.** The maintainer does each channel's one-time setup (accounts, approvals, keys, secrets) and decides when to tag; everything after the tag runs by itself. A new install channel is finished when its update is a job in `release.yml` (or, where a key must stay off CI, one command in RELEASE.md), its credentials are checked by the `check-credentials` job, and RELEASE.md lists it under "Automated Publishing", "Required Secrets" and step 6. A manual step that could be a job is a gap to close, not a step to document.

**ALWAYS follow [RELEASE.md](RELEASE.md) for every release.** Do not skip steps. This includes:

1. Pre-release checks: `rustup update stable` and `cargo update` (first), `cargo +<rust-version> check --all-targets` (the oldest supported Rust, from Cargo.toml), `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo build --release`, `cargo audit`, `cargo check --target x86_64-pc-windows-msvc --all-targets`
2. Manual testing with the release binary (`./target/release/proc --version`, `--help`, new features)
3. Version bump in ALL files: `Cargo.toml` (and `Cargo.lock`; `flake.nix` reads both and needs no bump), `pkg/npm/package.json`, `.claude-plugin/marketplace.json`, `skills/proc-cli/.claude-plugin/plugin.json`, `docs/_data/release.yml`
4. Documentation: `CHANGELOG.md` (then `python3 scripts/changelog_site.py` writes `docs/changelog.md` from it), `README.md`, `ROADMAP.md`, `src/lib.rs`, `skills/proc-cli/*.md`, `docs/commands/` — verify all reflect new changes
5. Commit, tag, push (tag push triggers CI for all package managers); then move the nixpkgs package (`pkg/nixpkgs/`) to the new version and its pull request (RELEASE.md, "After the tag: nixpkgs")
6. Verify CI completes successfully

## Documentation Files

- `README.md` — The front page (also on Docker Hub, which keeps 25,000 characters): what proc-cli does, where it runs, how to install it, the commands, and links to the full docs on proc-cli.com
- `CHANGELOG.md` — Keep a Changelog format, update with each release
- `RELEASE.md` — Release checklist and publishing process
- `ROADMAP.md` — The future only: candidate ideas, none promised until vetted against PHILOSOPHY.md. Update it with every change that adds, finishes or rethinks planned work; shipped items leave it (the CHANGELOG is the history)
- `PHILOSOPHY.md` — Project manifesto, principles, feature test: the criteria every ROADMAP idea is vetted against. Not tied to a version; it changes rarely and deliberately
- `CONTRIBUTING.md` — Contribution guidelines
- `SECURITY.md` — Security policy
- `skills/proc-cli/SKILL.md` — Agent Skills definition for LLM tool use; audited against the code every release (RELEASE.md, step 4)
- `skills/proc-cli/reference.md` — JSON output schemas for the skill
- `docs/commands/` — GitHub Pages per-command documentation

## Philosophy (Summary)

See `PHILOSOPHY.md` for the full manifesto.

**Principles:** Semantic, Explicit, Complete, Fast, Lightweight, Reproducible, Obvious

**The Feature Test** — every feature must pass:
1. Does it fit "process and port management"?
2. Can it be expressed in one obvious command?
3. Does it make the common case effortless?
4. Is user intent explicit?
5. Does it deepen proc-cli's command of its domain?
6. Does it follow our conventions?
7. Does it serve both readers? Easy for people in the default output; complete and stable for programs in `--json` (scripts need it stable, agents need it complete, facts never instructions)

**Vet an idea before proposing it.** An idea from anyone (the maintainer, an issue, an agent, another session) is a hypothesis. Before offering to build it, or writing it into ROADMAP.md:

- Answer all seven questions, not the one or two that fit, and say which it fails.
- Check every command it touches, and whether something already does the job: another command or flag, a tip in `src/core/guesses.rs`, a hint in `src/main.rs`, the docs.
- Put those answers in the proposal and in the ROADMAP entry, so whoever decides reads them before deciding.

Example: `proc by` taking several names (`proc by uv python`) looked like a gap, but `proc list uv python` already takes several names, so the change became a tip on the error. A `proc cmd` tip failed the rule for guesses (only other tools' common habits), and `pgrep -f` and `pkill -f` already point to `--cmd`.

**Out of scope:** Service management, containers, remote processes, GUIs, historical data.
