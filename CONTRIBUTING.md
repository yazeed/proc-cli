# Contributing to proc-cli

Thank you for your interest in contributing to proc-cli! This document provides guidelines and instructions for contributing.

## Code of Conduct

By participating in this project, you agree to abide by our [Code of Conduct](CODE_OF_CONDUCT.md).

## How to Contribute

### Reporting Bugs

Before creating a bug report, please check the [existing issues](https://github.com/yazeed/proc-cli/issues) to see if the problem has already been reported.

When creating a bug report, please include:

1. **Environment details**:
   - Operating system and version
   - Rust version (`rustc --version`)
   - proc-cli version (`proc --version`). A build from `main` prints `-dev (branch@commit, N commits after vX.Y.Z)` after the number, so include the whole line

2. **Steps to reproduce**:
   - What commands did you run?
   - What did you expect to happen?
   - What actually happened?

3. **Additional context**:
   - Error messages (full output)
   - Screenshots if applicable

### Suggesting Features

Feature suggestions are welcome! Please create an issue with:

1. A clear description of the feature
2. Use cases and examples
3. Any alternatives you've considered

### Pull Requests

1. **Fork the repository** and create your branch from `main`

2. **Set up the development environment**:
   ```bash
   git clone https://github.com/yazeed/proc-cli
   cd proc-cli
   cargo build
   ```

3. **Make your changes**:
   - Write clear, concise commit messages
   - Add tests for new functionality
   - Update documentation as needed

4. **Run the test suite**:
   ```bash
   cargo test
   cargo fmt -- --check
   cargo clippy --all-targets -- -D warnings
   ```

5. **Submit a pull request**:
   - Provide a clear description of the changes
   - Reference any related issues as `(#123)`. A fixed issue is closed when the release that contains the fix ships
   - Leave **Allow edits by maintainers** on, so small fixes (a conflict, a CHANGELOG line) can go straight onto your branch
   - PRs are merged with **Rebase and merge**, so your commits land on `main` with you as their author

## Development Setup

### Prerequisites

- Rust 1.88 or later (the sysinfo dependency requires it). Work on the latest stable (`rustup update stable`): CI lints and tests with it, and an older toolchain can miss lints CI reports
- Git

### Building

```bash
# Debug build
cargo build

# Release build
cargo build --release

# Run tests
cargo test

# Run with verbose output
cargo test -- --nocapture
```

### Code Style

We follow standard Rust conventions:

```bash
# Format code
cargo fmt

# Check formatting
cargo fmt -- --check

# Run linter (tests included, as CI runs it)
cargo clippy --all-targets -- -D warnings
```

### Project Structure

```
proc/
├── src/
│   ├── main.rs           # CLI entry point, routing, JSON errors, exit codes
│   ├── cli.rs            # clap definitions (Cli, Commands)
│   ├── lib.rs            # Library exports
│   ├── error.rs          # Error types and exit codes
│   ├── test_support.rs   # Helpers shared by tests
│   ├── commands/         # One file per command
│   │   ├── mod.rs
│   │   ├── by.rs, find_in.rs, for_file.rs, list.rs, on.rs, ports.rs
│   │   ├── held.rs       # What on, info, for and why share: ports, connections, the card
│   │   ├── info.rs, tree.rs, why.rs, stuck.rs, orphans.rs, watch.rs, wait.rs
│   │   └── kill.rs, stop.rs, free.rs, freeze.rs, thaw.rs, unstick.rs
│   ├── core/             # Core abstractions
│   │   ├── mod.rs
│   │   ├── apply.rs      # Run an action on each target
│   │   ├── connections.rs # Connections to a listening port: counts, states, peers
│   │   ├── filters.rs    # Shared filter utilities
│   │   ├── name_match.rs # Exact name vs --cmd matching
│   │   ├── port.rs
│   │   ├── process.rs
│   │   └── target.rs     # Target parsing and resolution
│   └── ui/               # Output formatting
│       ├── mod.rs
│       ├── card.rs       # The process card on, info, for and why print
│       ├── format.rs
│       ├── output.rs
│       └── table.rs      # The one process table
├── tests/                # Integration tests
├── scripts/              # Coverage tooling
├── Cargo.toml
└── README.md
```

## Areas to Contribute

### Good First Issues

Look for issues labeled `good first issue` - these are great starting points:

- Documentation improvements
- Error message enhancements
- Test coverage improvements

### Medium Complexity

- Platform-specific bug fixes
- Performance optimizations
- Output formatting improvements

### Advanced

- New commands
- Cross-platform compatibility
- Advanced features (watch mode, process trees)

## Testing

### Running Tests

```bash
# Run all tests
cargo test

# Run specific test
cargo test test_find_all_processes

# Run tests with output
cargo test -- --nocapture
```

### Writing Tests

- Unit tests go in the same file as the code being tested
- Integration tests go in the `tests/` directory
- Use descriptive test names

Example:
```rust
#[test]
fn test_find_process_by_name() {
    let processes = Process::find_by_name("cargo", NameMatch::Exact).unwrap();
    assert!(!processes.is_empty());
}
```

### What a change is tested for

Line coverage says a line ran, not that its behaviour is pinned. A change that adds or alters a command, flag, argument or output gets tests for the cases people and agents meet, in the suite that holds that kind of case:

- **Behaviour through the real binary:** the command's own file (`cmd_actions.rs`, `cmd_find.rs`, `cmd_free.rs`, `cmd_inspect.rs`, `cmd_list.rs`, `cmd_ports.rs`, `cmd_watch.rs`), with every target form it takes (`:port`, PID, name, several targets) and every filter (`--in`, `--by`, `--start-time`)
- **A new flag:** a case in the flag matrix (`tests/flags.rs`); `every_flag_is_exercised` fails until there is one
- **JSON:** one document, `action`, `success`, exit codes and `reason` (`cli_json.rs`, and the checker in `tests/contract/` that runs on every JSON document a test reads); `not_found` for targets that match nothing (`cmd_not_found.rs`)
- **Bad input:** missing or bad values, unknown flags, empty arguments (`parser_errors.rs`, generated from the CLI definition), and inputs that used to look like an answer (`silent_failures.rs`)
- **Pipes and closed output:** stdout or stderr that can't take the bytes, a reader that stops early (`hostile_io.rs`)
- **A terminal, or none:** confirmation prompts and the `watch` screen through a pseudo-terminal (`terminal.rs`); the same command without a terminal must exit 4, not ask. On Unix proc-cli runs there as a shell's foreground job, through `examples/session`, so its exit doesn't revoke the terminal before the test has read it (FreeBSD and NetBSD drop unread output then)
- **Ordering and several holders:** stable output order (`order.rs`), a port held over IPv4 and IPv6 at once (`cmd_port_holders.rs`)
- **Anything that waits:** `timing.rs`, so a timeout or a wait that never returns fails fast
- **Guesses:** a new command, alias, flag or flag value: check it against the guess table ("Guesses: habits from other tools", below). If it takes a guessed spelling, the row moves to its new answer in the same commit; a borrowed short letter with another meaning needs a recorded decision. `tests/guesses.rs` fails until both are done
- **Docs:** examples never pair `--yes` with a name (`doc_examples.rs`); every command, flag, short flag, accepted value, exit code and `reason` is written where people and programs look, read from the CLI definition and the `REASON_*` constants (`docs_coverage.rs`, which lists every miss at once)

Tests aim proc-cli only at processes they started themselves (a copy of `examples/listener.rs` under its own name in a fresh temp directory, or a shell the test owns), so the suite can run on a machine that is busy with other work.

### Tests that can't run everywhere

A test that needs what a machine may lack (an IPv6 loopback, lsof on macOS, fstat on the BSDs) calls `skip::skipped("why")` and returns, so a laptop, a container or the Nix sandbox can still run the suite. CI's test and coverage jobs set `PROC_TESTS_MUST_RUN=1`, which makes that call fail the test instead: there, a skip would hide a test that never ran. Never skip with a bare `return` or a print of your own.

### Nix

`nix flake check -L` builds proc-cli from `Cargo.lock` and runs this whole suite in Nix's build sandbox, on Linux and macOS in CI. The sandbox has no real `$HOME`, a bare `PATH`, its own process namespace, and the system's `coreutils` may be one multi-call binary, so a test must not assume a home directory, a tool the machine happens to have, that `sleep` runs under another name, or that the machine has more than one process tree. `flake.nix` sets `$HOME` for the terminal tests and adds the tools the tests call, since the `PATH` has neither `/bin` nor `/usr/sbin` (`procps` on Linux; Apple's `ps`, `darwin.ps`, and `lsof` on macOS, where proc-cli reads ports with `lsof`); it never turns the tests off. A test the sandbox must stop is skipped by exact name in `checkFlags`, with the reason beside it. Without Nix installed, run the check in the `nixos/nix` Docker image (`--privileged` for the sandbox, and `NIX_CONFIG="experimental-features = nix-command flakes"`).

### FreeBSD and NetBSD

GitHub has no BSD runners, so the `bsd` job in CI boots FreeBSD 15.1 and NetBSD 11.0 virtual machines on a Linux runner (`vmactions/freebsd-vm`, `vmactions/netbsd-vm`) and runs the whole suite in each, with only Rust installed (ports come from `sockstat` and open files from `fstat`, both in the base system). The same job then builds the release binary natively with `scripts/bsd-build.sh` and runs it; release.yml's `build-bsd` job does the same for a tag. They aren't cross-compiled: cross's FreeBSD image has no `libgeom` and its NetBSD image no `libkvm` or `libexecinfo`, which proc-cli links. Neither OS is in the coverage merge, so code that only exists on a BSD is checked by that job's tests alone. Nix's macOS sandbox is another environment the plain macOS jobs don't have: it refuses local network listeners without `__darwinAllowLocalNetworking` and can't read `/etc/passwd`, so the CI Nix job on macOS runs with `sandbox = relaxed`, as nixpkgs reviewers build.

Two rules keep proc-cli correct there:

- **Every sysinfo refresh goes through `sysinfo_locked`** (`src/core/process.rs`), or `refreshed_system()` for a full snapshot. FreeBSD's libkvm reads command lines into buffers shared by the whole program, so two threads refreshing at once crash proc-cli (the tests run in parallel threads and found it). The lock also points stderr at `/dev/null` while it refreshes, because libprocstat prints a warning there for every process that exits mid-read.
- **CPU time comes from `cpu_time_ms`**, never from sysinfo's `accumulated_cpu_time` directly. On NetBSD sysinfo counts it in hundredths of a second and rounds it to whole seconds, so a process spinning at 100% read 0% over a 0.2 s window; `cpu_time_ms` reads the kernel's counter there.

Four tests of a deleted working directory are ignored on both, with the reason in the attribute: once a directory is deleted, FreeBSD shows `-` for the path and NetBSD none at all, so `proc in` has nothing to match.

### Coverage

CI fails a change that lowers line coverage or leaves a flag without a test. The `Coverage gate` job checks:

- 100% of the lines in `src/`, merged across Linux, macOS and Windows. A line counts as covered if it ran on any of the three, so code that only exists on one OS is measured on that OS
- Every long and short flag of every process command is exercised: `every_flag_is_exercised` in `tests/flags.rs` walks the CLI definition and fails for a long flag, or a short flag (`-j`), that no test spells. It skips `completions` and `manpage`, `--help`/`-h` and `--version`/`-V`
- All three lcov files are present. If one OS's coverage job fails, the gate fails instead of judging a partial merge
- No file in `src/` that contains code has no coverage data, which would mean it was never compiled or linked

When the gate is given several lcov files (as in CI), it prints each file's own total right after the merged `TOTAL` line, labelled by file name (`lcov-windows-latest.info`, `lcov-macos-latest.info`, ...). With one file it prints no extra lines. Those totals are for information only and decide nothing: the merged 100% is the only rule. The percentage is cut to one decimal, not rounded, so an OS that misses a single line never reads as 100.0%. A low total shows that an OS runs far fewer lines than the others, which is worth a test on that OS, not an exclusion.

To measure locally:

```bash
scripts/coverage-local.sh
```

It runs the suite in a Linux container at your machine's architecture and prints the same per-file report, listing every uncovered line. It covers Linux only: lines that exist only on macOS or Windows show as uncovered locally and are measured in CI, and so do the few that only run for a user who isn't root (the container runs as root). It needs 10 GB free where it writes (`OUT_DIR`, by default under your temp folder) and won't start with less; when it ends, however it ends, only `lcov.info` and the logs are left there, and the `rust:1-bookworm` image is removed if the run pulled it.

Lines that cannot be exercised go in `coverage-exclusions.txt`, one `src/path.rs:START-END  reason` per line. An entry needs a reason that says why the line cannot run, and the maintainer's approval before it is added. An entry that hides no uncovered line is stale and fails the gate, so delete it when the code it covered gets a test.

## Guesses: habits from other tools

People type the spellings of the tools they know: `lsof -i :3000`, `kill-port 3000`, `ps aux`, `taskkill /PID 1234 /F`. A **guess** is a command line that proc-cli rejects, or reads differently from the tool it was borrowed from. The table below is the convention: every guess proc-cli answers is one row of `GUESSES` in `src/core/guesses.rs` and one row of `tests/guesses.rs`, and this file lists each. A guess gets one of three answers:

- **tip**: the line fails as it always did, and the error names proc-cli's spelling with the user's own values (`3000` becomes `:3000`). The exit code and the `reason` stay what they were.
- **works**: the spelling runs, because it means exactly what proc-cli already does, and proc-cli says in its own words what it did. It is hidden from `--help`, the completions and the man page, because those teach proc-cli's own spelling.
- **plain**: the error is clap's or proc-cli's own, with no tip. No tip beats a wrong tip. No entry has this answer today: a habit proc-cli answers right already, or does no job for, gets no row at all.

The rules, which every row follows:

- **R1, explicit binds everything.** A guess can change what proc-cli says, never what it does and never which processes a target selects. `:3000` is a port, a number is a PID, anything else is a name, with no exceptions. A tip can say "port 3000 is `:3000`"; `proc kill 3000` never kills what is on port 3000.
- **R2, a spelling works only if** it has one meaning in the tool it comes from and that is exactly something proc-cli already does; it is an error today, so it adds a spelling and changes none; it adds no target or filter spelling; it makes no command that changes processes looser (no less confirmation, no wider match, no stronger signal); it gives no letter a second meaning across commands; it parses as a proc-cli argument (a hidden flag or value; the one rewrite of the command line is a leading `:port`); and proc-cli says what it did, in its output when that already says it, otherwise in a `note:` on stderr that `--json` leaves out.
- **R3, a tip names proc-cli's spelling** using the user's own values. When a line has two likely readings, the tip names proc-cli's spelling for each (`PID 3000 is 3000, port 3000 is :3000`) and takes neither. A number typed where a command goes (`proc 3000`, `who 3000`) names only the reading the machine has when it has one: the port when something listens on it and no process has that PID, the PID the other way round; both when both or neither are there, or the port table can't be read.
- **R4, no reading means no tip.** A guess with no reading in proc-cli's domain (`-u root`), or with more readings than one line can name, gets a plain error.
- **R5, how far a tip goes.** It may name proc-cli's spelling for each likely reading of what was typed, and report a read-only fact that costs one more lookup (what holds port 3000). It never runs the other reading, never gives a ready-to-run line with `--yes`, never appears when the input found what it named (except the note when both readings of a number are live), never searches further, and never becomes a JSON key a script could act on. Tips stay in the text of `error`; `hints_are_never_json_keys` fails on a key named `hint`, `tip`, `try`, `suggestion` or `did_you_mean`.
- **R6, intent first, spelling second.** The table of borrowed spellings is checked first; edit distance is a fallback and only for real typos.
- **R7, releases.** In a 2.x minor JSON only grows (no `reason` changes, no key removed), no command that works today changes its exit code, and no existing spelling changes meaning. A line that fails today may start to work or fail with a better message. Messages, tips and notes may change; scripts branch on `reason`, never on the text of `error`.
- **R8, the table is the convention.** A new command, alias or flag is checked against it (see "What a change is tested for" above).
- **R9, only common habits get a row.** A tool gets an entry when its tldr page exists (tldr-pages, checked at commit `8cf999bedf`, 2026-12-11); for a tool tldr lacks, the vendor's own examples decide the flags (Microsoft Learn for the PowerShell cmdlets), and the tool needs at least as many Stack Overflow posts as `fuser` has (315). The Stack Exchange counts are a cross-check only: their phrase search breaks on `:` and on short tokens. A flag gets a reading when it is one of its tool's examples. How a tool names its target is part of its entry (`/PID` and `/IM`, `-Name` and `-Id`, lsof's `-i`). An entry reads only the flags it knows: any other flag means no tip, never the entry's default tip. One signal table serves `kill`, `killall` and `pkill`: KILL and 9 are `proc kill`, TERM and 15 are `proc stop`, STOP is `proc freeze`, CONT is `proc thaw`, and any other signal gets no tip, because `proc stop --signal` sends KILL after `--timeout` and a reload signal must not end in KILL. A row exists to change what proc-cli says. Re-check the tldr pages when a release adds rows, and record the commit.

Windows verbs, switches and PowerShell parameters ignore case, so `taskkill`, `TASKKILL`, `/pid` and `/PID` read the same, and so do `Stop-Process` and `stop-process`. `-Name`, `-NAME` and `-Id` reach their rows after `proc kill`, `proc ps` and `proc list`. Lowercase `-name` reaches the `kill` row only: after `ps` or `list`, clap reads `-n ame` as `--limit` first, so the line is a plain error.

`tests/guesses.rs` runs every row of the table through the real binary, human and `--json`, and fails when a row is missing for an entry, when this table misses an entry, when a new command, alias or flag takes a spelling a row answers, and when a new short flag takes a letter another tool gave a meaning.

| Typed | From | Answer |
|---|---|---|
| `proc fuser` | `fuser -k 3000/tcp` | tip: what holds port 3000, killed and checked free: `proc free :3000`. `-k` (`--kill`) and `-v` (`--verbose`) are read; any other flag (a signal like `-HUP`, `-s`): no tip |
| `proc kill-port` | `kill-port 3000` | tip: what holds port 3000, killed and checked free: `proc free :3000`. `--port`, `--method` and `--force` (which `portview kill 3000 --force` uses) are read; any other flag (`--verbose`): no tip |
| `proc killall` | `killall node` | tip: every process named node, sent TERM like killall: `proc stop node` (`proc kill node` sends KILL). The signal typed is read: `-9` is `proc kill node`, `-STOP` is `proc freeze node`, `-CONT` is `proc thaw node`, any other (`-HUP`): no tip |
| `proc pkill` | `pkill -f node` | tip: `pkill node`: every process named node, sent TERM like pkill: `proc stop node` (`proc kill node` sends KILL); `pkill -f node`: node anywhere in the command line: `proc stop node --cmd` (`proc kill node --cmd` sends KILL). The signal typed is read as for `killall` |
| `proc what` | `what :3000` | tip: a port (`what :3000`): what is on port 3000: `proc on :3000`; a bare number (`what 3000`) names both readings, or the one the machine has: port 3000 is `proc on :3000`, PID 3000 is `proc on 3000` |
| `proc who` | `who 3000` | tip: a bare number (`who 3000`) names both readings, or the one the machine has: port 3000 is `proc on :3000`, PID 3000 is `proc on 3000`; a port (`who :3000`): what is on port 3000: `proc on :3000` |
| `proc whois` | `whois :3000` | tip: a port (`whois :3000`): what is on port 3000: `proc on :3000`; a bare number (`whois 3000`) names both readings, as for `who` |
| `proc find` | `find node` | tip: processes named node: `proc by node` |
| `proc search` | `search node` | tip: processes named node: `proc by node` |
| `proc grep` | `ps \| grep node` | tip: node anywhere in the name or command line: `proc by node --cmd` |
| `proc show` | `show 1` | tip: everything about PID 1: `proc info 1` |
| `proc pid` | `pid 1234` | tip: everything about PID 1234: `proc info 1234` |
| `proc lsof` | `lsof -i :3000` | tip: what is on port 3000: `proc on :3000`; proc-cli sees TCP ports only |
| `proc netstat` | `netstat -tlnp` | tip: the listening TCP ports with their process: `proc ports` |
| `proc ss` | `ss -tlnp` | tip: the listening TCP ports with their process: `proc ports` |
| `proc port` | `port 3000` | tip: port 3000: `proc on :3000`; every port: `proc ports` |
| `proc ports 3000` | `ports 3000` | tip: `proc ports` lists every port; one port is `proc on :3000` |
| `proc ports :3000` | `ports :3000` | tip: `proc ports` lists every port; one port is `proc on :3000` |
| `proc pgrep` | `pgrep -f node` | tip: `pgrep node`: processes named node: `proc by node`; part of a name or command line, like pgrep: `proc by node --cmd`; `pgrep -f node`: node anywhere in the command line, like pgrep -f: `proc by node --cmd` |
| `proc pause` | `pause node` | tip: pausing is freeze: `proc freeze node` (`proc thaw node` resumes) |
| `proc resume` | `resume node` | tip: resuming is thaw: `proc thaw node` |
| `proc i` | `i` | tip: i is info, which needs a target: `proc info node`; processes in a directory are `proc in .` |
| `proc htop` | `htop -p 1` | tip: bare `htop`: a live view: `proc watch` (or `proc top`); `htop -p 1`: PID 1, live: `proc watch 1` |
| `proc pstree` | `pstree` | tip: the process tree: `proc tree` |
| `proc procs` | `procs node` | tip: `procs node`: processes named node: `proc by node` (part of a name: `--cmd`); bare `procs`: every process: `proc list` |
| `proc portview` | `portview 3000` | tip: `portview 3000` names both readings, or the one the machine has: port 3000 is `proc on :3000`, PID 3000 is `proc on 3000`; `portview kill 3000`: what holds port 3000, killed and checked free: `proc free :3000` |
| `proc taskkill` | `taskkill /PID 1234 /F` | tip: reads only `/PID`, `/IM`, `/F` and `/T`, in any case. With `/F` it is `proc kill 1234` (proc-cli asks first; `--yes` skips the question); without, `proc stop 1234`; with `/T` the tip is `proc kill 1234 kills PID 1234 only, not its children; to see them: proc tree 1234` (`proc stop` without `/F`). Any other switch, a wildcard or no target: no tip |
| `proc tasklist` | `tasklist` | tip: every process: `proc list`. Reads only `/FO`: `/FO CSV` is `proc list --json` (JSON, not CSV), `/FO TABLE` and `/FO LIST` are `proc list`; any other switch: no tip |
| `proc stop-process` | `Stop-Process -Name node -Force` | tip: Stop-Process is KILL, like `proc kill node` (proc-cli asks first; `--yes` skips the question). Reads `-Name`, `-Id`, a bare number, `-Force`, `-Confirm` and `-PassThru`; any other parameter, a bare name, a comma list or a wildcard: no tip |
| `proc get-process` | `Get-Process -Name node` | tip: what it lists, never an acting verb: `proc list`, `proc by node`, `proc info 1234`. Reads `-Name`, `-Id`, a bare name and `-IncludeUserName`; any other parameter, a wildcard or two readings: no tip |
| `proc 3000` | `proc 3000` | tip: both readings, or the one the machine has (R3): port 3000 is `proc on :3000`, PID 3000 is `proc on 3000` |
| `proc node` | `proc node` | tip: processes named node: `proc by node` |
| `proc kill --port` | `kill-port --port 3000` | tip: a port is a target, written `:3000`: `proc kill :3000` |
| `proc kill -p` | `pkill -p 3000` | tip: proc-cli takes the target itself: PID 3000 is `3000`, port 3000 is `:3000` |
| `proc kill --pid` | `kill --pid 1` | tip: a PID is a target, the number itself: `proc kill 1` |
| `proc free -k` | `fuser -k 3000/tcp` | tip: free always kills what holds the port, like fuser -k: `proc free :3000` |
| `proc free --port` | `kill-port --port 3000` | tip: a port is a target, written `:3000`: `proc free :3000` |
| `proc on --port` | `lsof --port 3000` | tip: a port is a target, written `:3000`: `proc on :3000` |
| `proc on -i` | `lsof -i :3000` | tip: `-i` is `--in`, a directory; `lsof -i :3000` is `proc on :3000` |
| `proc ports --port` | `netstat --port 3000` | tip: one port is a target: `proc on :3000` |
| `proc ports -tlnp` | `ss -tlnp` | tip: `proc ports` already lists listening TCP ports, as numbers, with their process |
| `proc ports --listening` | `netstat --listening` | tip: every port `proc ports` lists is a listening port: `proc ports` |
| `proc ports --tcp` | `netstat --tcp` | tip: `proc ports` lists TCP ports only: `proc ports` |
| `proc ports -a` | `netstat -a` | tip: every port `proc ports` lists is a listening port: `proc ports` |
| `proc ports -n` | `netstat -n` | tip: `-n` is `--limit` here; ports are always shown as numbers: `proc ports` |
| `proc list --port` | `list --port 3000` | tip: list has no port filter; what is on port 3000: `proc on :3000` |
| `proc list --pid` | `ps --pid 1` | tip: a PID is a target: `proc info 1` |
| `proc list --listening` | `netstat --listening` | tip: the listening ports: `proc ports` |
| `proc by --port` | `by --port 3000` | tip: by has no port filter; what is on port 3000: `proc on :3000` |
| `proc by --pid` | `pgrep --pid 1` | tip: a PID is a target: `proc info 1` |
| `proc by --listening` | `netstat --listening` | tip: the listening ports: `proc ports` |
| `proc in --port` | `in --port 3000` | tip: in has no port filter; what is on port 3000: `proc on :3000` |
| `proc for --port` | `for --port 3000` | tip: for has no port filter; what is on port 3000: `proc on :3000` |
| `proc watch --port` | `top --port 3000` | tip: watch has no port filter; what is on port 3000: `proc on :3000` |
| `proc kill --name` | `kill --name node` | tip: a name is a target: `proc kill node` (`--by node` only narrows other targets) |
| `proc list --name` | `list --name node` | tip: a name is a target: `proc list node` |
| `proc by --name` | `by --name node` | tip: a name is a target: `proc by node` |
| `proc kill -Id` | `kill -Id 1234` | tip: a PID is a target, the number itself: `proc kill 1234`; `-Force`, `-Confirm` and `-PassThru` add nothing, any other parameter: no tip |
| `proc kill -Name` | `kill -Name node` | tip: a name is a target: `proc kill node`; proc-cli always forces, and asks before it kills (`-Force` and `-Confirm` are read, any other parameter: no tip) |
| `proc list -Name` | `ps -Name node` | tip: a name is a target: `proc list node`. Only `-Name` and `-NAME` reach this row; lowercase `-name` after `ps` or `list` is read by clap as `-n ame` and fails plain |
| `proc list -Id` | `ps -Id 1234` | tip: a PID is a target: `proc info 1234`. Any other parameter: no tip |
| `proc kill --all` | `kill --all node` | tip: a name already matches every process named node: `proc kill node --dry-run` lists them |
| `proc kill -f` | `pkill -f node` | tip: matching the whole command line (pkill -f) is `--cmd` in proc-cli: `proc kill node --cmd`. Any other flag (a signal like `-HUP`): no tip |
| `proc by -f` | `pgrep -f node` | tip: matching the whole command line (pgrep -f) is `--cmd` in proc-cli: `proc by node --cmd` |
| `proc kill -KILL` | `kill -KILL 1` | tip: `proc kill` always sends KILL: `proc kill node`. A second signal or any other flag (`-s HUP`, `-u root`): no tip, and no flag's value is read as a target |
| `proc kill -SIGKILL` | `kill -SIGKILL 1` | tip: `proc kill` always sends KILL: `proc kill node`, as `-KILL` says |
| `proc kill -s` | `kill -s KILL 1` | tip: the signal is read: KILL or 9: `--signal` takes only KILL, and `proc kill` always sends KILL: `proc kill node`; TERM or 15: `proc kill` always sends KILL, TERM is `proc stop node` (or `proc kill node --graceful`); STOP: `proc freeze node`; CONT: `proc thaw node`; any other (`HUP`): no tip. Any other flag on the line (`-u root`): no tip |
| `proc kill -STOP` | `kill -STOP 1` | tip: pausing is freeze: `proc freeze 1234` (`proc thaw 1234` resumes). Any other flag (`-u root`, a second signal): no tip |
| `proc kill -SIGSTOP` | `kill -SIGSTOP 1` | tip: pausing is freeze: `proc freeze 1234` (`proc thaw 1234` resumes). Any other flag: no tip |
| `proc kill -CONT` | `kill -CONT 1` | tip: resuming is thaw: `proc thaw 1234`. Any other flag: no tip |
| `proc kill -SIGCONT` | `kill -SIGCONT 1` | tip: resuming is thaw: `proc thaw 1234`. Any other flag: no tip |
| `proc kill --force` | `kill --force 1` | tip: `proc kill` always forces (KILL): `proc kill node`. Any other flag (a signal like `-HUP`): no tip |
| `proc stop --force` | `stop --force node` | tip: stop already forces: KILL follows after `--timeout` (10 s); KILL now is `proc kill node`, sooner is `--timeout 2` |
| `proc stop -9` | `stop -9 node` | tip: stop sends TERM, then KILL after `--timeout`; KILL now is `proc kill node` |
| `proc stop -s` | `kill -s TERM 1` | tip: the signal flag is `-S` (`--signal`): `proc stop node -S TERM` |
| `proc kill -9` | `kill -9 1` | works: runs as `proc kill`, which always sends KILL; the note on stderr says `-9` changes nothing |
| `proc kill --signal` | `kill --signal KILL 1` | works: signal 9 is KILL, which `proc kill` always sends; the note on stderr says so |
| `proc stop --signal` | `kill -s 9 1` | works: `proc stop` sends the signal a number names, from 1, 2, 3, 6, 9 and 15; the note on stderr says how proc-cli writes it (`--signal KILL`) |
| `proc list -ef` | `ps -ef` | tip: `proc list` already lists every process (typed as `proc ps`, the tip says `proc ps` and adds "like ps -ef") |
| `proc list -e` | `ps -e` | tip: `proc list` already lists every process (typed as `proc ps`, the tip says `proc ps` and adds "like ps -ef") |
| `proc list -A` | `ps -A` | tip: `proc list` already lists every process (typed as `proc ps`, the tip says `proc ps` and adds "like ps -ef") |
| `proc list -ax` | `ps -ax` | tip: `proc list` already lists every process (typed as `proc ps`, the tip says `proc ps` and adds "like ps -ef") |
| `proc list -a` | `ps -a` | tip: `proc list` already lists every process |
| `proc list --all` | `ps --all` | tip: `proc list` already lists every process |
| `proc list -C` | `ps -C node` | tip: processes named node, like ps -C: `proc ps node` |
| `proc list -f` | `ps -f` | tip: full command lines (ps -f) are `proc list -v`; matching them (pkill -f) is `--cmd` |
| `proc list --sort -cpu` | `ps --sort -cpu` | tip: `--sort cpu` already puts the biggest first: `proc list --sort cpu` |
| `proc list --sort rss` | `ps --sort rss` | tip: mem is the resident memory, ps's rss: `proc list --sort mem` |
| `proc list --top` | `ps --top 5` | tip: the first 5 rows: `proc list --limit 5` (`-n 5`) |
| `proc list --head` | `ps --head 5` | tip: the first 5 rows: `proc list --limit 5` (`-n 5`) |
| `proc list --tree` | `ps --tree` | tip: the process tree: `proc tree` |
| `proc info -p` | `lsof -p 1` | tip: a PID is a target: `proc info 1` |
| `proc watch -p` | `top -p 1` | tip: a PID is a target: `proc watch 1` |
| `proc watch -o cpu` | `top -o cpu` | tip: sorted by CPU: `proc watch --sort cpu` |
| `proc watch -o mem` | `top -o mem` | tip: sorted by memory: `proc watch --sort mem` |
| `proc list -r` | `ps -r` | tip: by CPU, biggest first: `proc ps --sort cpu` |
| `proc list -m` | `ps -m` | tip: by memory, biggest first: `proc ps --sort mem` |
| `proc list -o ppid=` | `ps -o ppid= -p 1` | tip: the parent of PID 1234: `proc info 1234` (the whole chain: `proc why 1234`) |
| `proc ps aux` | `ps aux` | works: read as a name, as `ps aux` lists every process; proc-cli says so on stderr |
| `proc ps ax` | `ps ax` | works: read as a name, as `ps ax` lists every process; proc-cli says so on stderr |
| `proc ps axu` | `ps axu` | works: read as a name, as `ps axu` lists every process; proc-cli says so on stderr |
| `proc ps auxf` | `ps auxf` | works: read as a name, as `ps auxf` lists every process; proc-cli says so on stderr |
| `proc ps auxww` | `ps auxww` | works: read as a name, as `ps auxww` lists every process; proc-cli says so on stderr |

## Commit Messages

Follow conventional commit format:

```
type(scope): description

[optional body]

[optional footer]
```

Types:
- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation changes
- `style`: Code style changes (formatting)
- `refactor`: Code refactoring
- `test`: Adding or updating tests
- `chore`: Maintenance tasks

Examples:
```
feat(commands): add proc watch command
fix(ports): handle IPv6 addresses correctly
docs: update installation instructions
```

## Release Process

Releases are managed by maintainers and follow [RELEASE.md](RELEASE.md).

## Questions?

- Open a [Discussion](https://github.com/yazeed/proc-cli/discussions) for questions
- Reach out to maintainers

Thank you for contributing to proc-cli!
