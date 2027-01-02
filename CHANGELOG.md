# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- **`proc by uv python` points to `proc list`:** `by` takes one name, and the error now ends `tip: by takes one name; list takes several: proc list uv python`, with your other flags kept. The exit code is still 4

### Changed

- **`proc stop --signal HUP` (and USR1, USR2, STOP, CONT) says that it still stops the process:** `note: stop --signal HUP still stops the process: if it is running 10s after HUP, it is force-killed (SIGKILL)`, on stderr. These signals don't usually end a program, and `stop` force-kills whatever is still running after `--timeout`, so it is no way to reload one. The example in `proc --help` is now `proc stop nginx --signal INT`
- **The help and docs show how to find a script by its name:** `proc by server.py --cmd`, since a script's process is named `python` or `node`. In `proc --help`, `proc by --help`, the README and the `by` page
- **The README, the website's front page and the npm and PyPI pages lead with processes:** the line under the tagline, the comparison table and the examples cover finding a process by name, PID, folder or port, and the site's command reader opens on `proc kill node`. The demo shows a watcher stuck in a loop, what started it, what else is still running from the project, and stopping it. Nothing changed in proc
- **The website's command list and FAQ show processes in their examples:** `proc why 1234`, `proc kill node`, `proc wait 1234` and `proc freeze ffmpeg`, and the JSON example in the README and on the front page is `proc by node --json`. Examples for commands about ports still use ports. Nothing changed in proc
- **The agent skill corrects advice that could make an agent stop the wrong process:** `proc stop --signal HUP` is not a reload (like every `stop`, it force-kills a process still running after `--timeout`); `proc free :<port> --yes` stops whatever holds the port when it runs, so an agent stops its own processes by PID instead; names and folders copied from a preview are quoted; a failed stop is reported, not retried; and `exposure: local` is not taken as proof that a port is private. Nothing changed in proc
- **The agent skill, its JSON reference and its evals match what proc does,** checked claim by claim against the code: `proc watch` piped prints one snapshot (bound `watch --json` with `head -n`), `stop --timeout 0` and `free --wait 0` kill at once, `for` and `ports` can miss other users' processes without root, `unstick` leaves a target that isn't stuck alone (use `thaw` for a frozen one), `why --json` doesn't measure `cpu_percent`, and the pages list which commands have `not_found` and `left_out`. Every release now repeats that check. Nothing changed in proc
- **`proc stop --help` and `proc free --help` say that `--timeout 0` and `--wait 0` kill at once,** as they always did, and so do the `stop` and `free` pages
- **The demo on the website's front page has a pause button,** shows a still of `proc list` until it plays, and doesn't start by itself when your system is set to reduce motion. Nothing changed in proc
- **The docs tests pass on a computer where Finder has left a `.DS_Store` file in the skill's folder.** Nothing changed in proc
- **The PID vs PPID and nohup vs disown posts open with the answer:** each starts with what the terms mean or which to use, and the nohup post has a short answer at the top. Nothing changed in proc
- **The roadmap plans `proc reload` for 2.7.0 and, for 3.0.0, `stop --signal` taking only signals that end a process:** `proc reload nginx` would send SIGHUP and never force-kill, and `stop --signal USR1` would then point to it. Nothing changed in proc
- **The roadmap has a new idea:** a script's file name counting as a name, so `proc by server.py` would find `python server.py` without `--cmd`. Nothing changed in proc
- **A release that can't check its FreeBSD bug-tracker key now says what the tracker answered,** instead of stopping without a reason. Nothing changed in proc
- **Every release binary is run on its own system and processor before it is published,** the Intel Mac and ARM Linux ones included, which used to ship without being run. Nothing changed in proc
- **The website's changelog has every release, from 1.0.0 to the newest, in the same words as CHANGELOG.md.** It used to keep older wording of its own for 2.0.0 and earlier, and started at 1.7.3. Nothing changed in proc
- **Contributors check an idea against all seven questions of the feature test, and against every command, before proposing it** (CLAUDE.md, "Vet an idea before proposing it"). Nothing changed in proc
- **Examples and test data use generic names throughout,** and a test keeps paths, addresses and machine names from contributors' computers out of the repository. Nothing changed in proc
- **The tools that build, test and publish proc-cli are on their newest patch versions,** including the FreeBSD and NetBSD test machines. Nothing changed in proc
- **`proc watch` says which step failed when it can't use the terminal:** `System error: can't set the terminal to read single keys: Input/output error (os error 5)` instead of `System error: Input/output error (os error 5)`. The other two steps are `can't switch the terminal to the watch screen` and `can't read a key from the terminal`. The exit code is still 1 (`system_error`)
- **A terminal test that fails says whether proc had the terminal to itself,** so a rare failure on one system can be traced. Nothing changed in proc

### Fixed

- **`proc stuck --kill`, `proc orphans --kill` and `proc unstick` without a target no longer reach the shell or agent you run them from.** They could end it when it was busy, or (on macOS, where most apps have PID 1 as their parent) when it looked orphaned. Now they leave it out, as `kill node` already did, and say so: `⚠ Left out: zsh (PID 81340), which runs this proc`, with `left_out` in the JSON. `proc stuck` and `proc orphans` without `--kill` still list it, and a PID or port target still reaches it
- **`proc stop`, `proc kill --graceful` and `proc free` let a frozen process shut down cleanly.** They send SIGCONT right after SIGTERM (or the `--signal` you chose), as systemd does, so a process paused with `proc freeze` or Ctrl+Z that handles the signal itself (as servers that shut down cleanly do) can run its handler. Before, `stop` and `free` waited out their timeout and force-killed such a process, and `kill --graceful` reported it killed while it stayed frozen
- **A process that listens on a port on two addresses is reported by the one that reaches furthest.** A server on both `::1` and `0.0.0.0` could read `exposure: "local"` (`this machine only`) and be missing from `proc ports --exposed`, depending on which socket the system listed first. Now it reads `exposed`, in `ports`, `on`, `info` and every port object, and on Windows `proc ports` lists it once instead of once per address. With several processes on one port, the top-level `address` and `exposure` of `proc on :3000 --json` are now those of the holder that reaches furthest, not the lowest PID's, so `"local"` there means every holder is loopback only
- **`proc ports --exposed` lists every port the JSON calls `exposed`,** including one bound to a single network address such as `192.0.2.10`, which it used to leave out. `--local` is unchanged
- **`proc wait --json` reports each process as it was last seen:** its folder, command line, status and memory from a reading at most one `--interval` before it exited (or, under `still_running`, the latest), as the docs said. It used to give the reading taken when `wait` began
- **`proc unstick <target> --dry-run` says when a target isn't stuck,** as the real run does: `outcome: "not_stuck"` and `not_stuck_count` in the JSON, and `1 not stuck: would be left alone` under the table. It used to mark every target as one it would try to unstick, even one the real run would then leave alone
- **`proc info --by node` with no target says why it failed,** as the other commands already did: `info needs at least one target; --by filters the targets, it doesn't select them` (and the same for `--in`). Its usage line now reads `<TARGET>...` like every other command's, so the JSON `error` says `<TARGET>...` where it said `<TARGETS>...`

## [2.6.1] - 2026-12-29

### Added

- **Install with winget on Windows: `winget install yazeed.proc-cli`.** Each new version reaches winget once its moderators accept it. Nothing changed in proc
- **Blog post: [What's new in proc-cli 2.6: your habits from other tools get proc's spelling](https://proc-cli.com/posts/whats-new-in-proc-2-6/).** What 2.6.0 does when you type an `lsof`, `kill -9`, `ps aux`, `pkill` or `taskkill` habit, and what it means for scripts (nothing to change yet) and for coding agents. Nothing changed in proc
- **A privacy page: [proc-cli.com/privacy](https://proc-cli.com/privacy).** proc-cli never connects to the network and keeps no record of what you run; the page also covers the website and the install channels. Nothing changed in proc

### Changed

- **The agent skill reads less about your other processes.** It targets a port or PID before a name, and a name before a full listing, and narrows listings with `--in`, `--by` or `--limit`, so less of other programs' command lines, which can hold request data, reaches the agent. Nothing changed in proc
- **The Claude plugin installs from `skills/proc-cli/` and has a README** saying what it runs (only `proc` commands, and changing ones only after a preview and your yes) and what it sends or fetches (nothing). `npx skills add yazeed/proc-cli` and links to the skill are unchanged, and installs no longer include the maintainers' test files. Nothing changed in proc
- **The README is shorter:** what proc-cli does, where it runs and how to install it, with the flags, exit codes and JSON on [the commands page](https://proc-cli.com/commands). Docker Hub shows all of it again, and the out-of-date SafeSkill badge is gone. Nothing changed in proc
- **Dependency updates:** patch releases of `bitflags`, `libc`, `proc-macro2`, `rustix`, `serial2`, `smallvec`, `syn` and `thiserror`. Building from source still needs Rust 1.88 or later
- **Release and test tooling:** GitHub Actions updates, a longer time limit for the FreeBSD build, test data with generic names, and a channel check that reports the skill's security audits. Nothing changed in proc

### Fixed

- **A target that matches nothing is reported even when another matched only proc's own shell.** From zsh, `proc kill zsh my-typo` said only that zsh was left out; it now also says `No process found matching 'my-typo'`, and `--json` lists both in `not_found`. The same goes for `stop`, `on` and `why`; the exit code (2) is unchanged. Human output no longer prints a warning above an error that says the same
- **`proc for` on FreeBSD and NetBSD says when the system hides open files from users other than root,** instead of `No process found`: it exits 3 with `reason: "permission_denied"` and `proc can't see which processes have files open: this system shows them only to root (…)`. On FreeBSD that is `security.bsd.unprivileged_proc_debug=0`, or a jail without `allow.unprivileged_proc_debug`; run `proc for` as root there. Default settings are unchanged
- **FreeBSD: `pkg install proc-cli` works** from the `latest` package branch. [The install page](https://proc-cli.com/install) shows how to switch to it until the default `quarterly` branch has it in 2027Q1. Nothing changed in proc
- **The demo and the JSON examples are current.** The README's GIF and the home page's video show 2.x output (they showed 1.14.5), and the JSON examples read `processes`, every process on the port, instead of `process`, which is only the one with the lowest PID. Nothing changed in proc
- **The skill page no longer says the skill passes all three security audits;** it links their current verdicts. Nothing changed in proc

## [2.6.0] - 2026-12-15

### Added

- **`proc :3000` is the same as `proc on :3000`.** A port as the first argument (`:1` to `:65535`, alone or in a comma list) runs `on`, as in `proc :3000 :8080` or `proc :3000 --json`, with the same output and exit codes. `proc 3000` still gets the tip naming both readings, `proc :99999` and `proc --json :3000` are still errors, and `proc :3000 kill` looks up a process named `kill`
- **`proc on 5000` and the preview of `kill 5000` tell you when 5000 is also a port another process holds:** `note: 5000 is PID 5000 (node); port 5000 is :5000, held by ControlCenter (PID 671): proc on :5000`. The dry run and `[y/N]` question of `kill`, `stop`, `freeze`, `thaw` and `unstick` show it too (stderr, never with `--json`, or with `--yes` without `--dry-run`); `kill 5000 --yes` still acts on PID 5000 alone. **Library API:** `core` gains `both_readings` and `reading_notes`, and `Printer` gains `with_both_readings` and `print_reading_notes`
- **A number or another tool's port spelling that matches no process tells you who holds that port.** For `3000`, `3000/tcp`, `tcp:3000`, `localhost:3000` or `3000-3005`, the `⚠ Not found:` warning or the error adds a line such as `3000 is a PID to proc; port 3000 is :3000, held by node (PID 4242): proc on :3000`, and nothing new is selected. **Library API:** `ProcError` gains `TargetsNotFound { targets, hints, ports_only }` (exit 2, `reason` `not_found`), which exhaustive matches must handle; `Resolved` gains `hints` (add it to `Resolved { .. }` literals or end them with `..Resolved::default()`); `nothing_resolved` takes the hints as a fifth argument; and `core::guesses` gains `PortReading`, `Holders`, `port_spelling`, `target_hint`, `target_hints` and `miss_hint`
- **`proc list <name>` tells you which names matched nothing.** It says `⚠ No processes named 'aux'` instead of `⚠ No processes found`, or `⚠ Not found: aux` above the table when other names matched. With names, `--json` gains `not_found` (`[]` when all matched); the exit code stays 0, and `by`, `in`, `for` and `watch` are unchanged
- **`proc kill -9` and `proc kill --signal KILL` work,** as do `--signal SIGKILL` and `--signal 9`: they do what `proc kill` does, with a `note:` that it always sends KILL. `--signal TERM`, `STOP` or `CONT` exits 4 (`invalid_input`) before anything is looked up and names `proc stop`, `proc freeze` or `proc thaw`; any other signal says only `proc kill always sends KILL`
- **`proc orphans --min-uptime 3600` lists only orphans that have run for an hour or more,** and with `--kill` kills only those. An orphan whose start time can't be read (on macOS, another user's) is left out
- **[CONTRIBUTING.md](https://github.com/yazeed/proc-cli/blob/main/CONTRIBUTING.md) lists every habit from another tool and the answer it gets.** A habit changes what proc-cli says, never what it does. The agent skill now treats a `Try:` line as a suggestion to preview, never to run with `--yes`. Nothing changed in proc
- **Blog post: [What's new in proc-cli 2.2 to 2.5](https://proc-cli.com/posts/whats-new-in-proc-2-5/).** One card for a process, who can reach a port, `proc for <dir> -r`, man pages, new install channels and what a script may notice. Nothing changed in proc
- **Blog post: [SIGINT vs SIGTERM vs SIGKILL](https://proc-cli.com/posts/sigint-vs-sigterm-vs-sigkill/).** What each signal asks a process to do, the exit codes, and what `kill`, `docker stop` and `proc stop` send. Nothing changed in proc
- **Blog post: [PID vs PPID](https://proc-cli.com/posts/pid-vs-ppid-parent-process-pstree/).** How to find a process's parent and see the process tree on Linux and macOS. Nothing changed in proc
- **[RELEASE.md](https://github.com/yazeed/proc-cli/blob/main/RELEASE.md) says when to expect a release,** and every minor and major one gets a "What's new" post. Nothing changed in proc

### Changed

- **A command you type from another tool gets the proc spelling, with your own port, PID or name.** `lsof -i :3000`, `fuser -k 3000/tcp`, `kill-port 3000`, `pgrep node`, `pkill -f node`, `pstree`, `htop` and 17 more (`what`, `who`, `whois`, `find`, `search`, `grep`, `show`, `pid`, `killall`, `netstat`, `ss`, `port`, `pause`, `resume`, `procs`, `portview`, and `i` with no target) end with a tip such as `proc on :3000` or `proc stop node`. Nothing is run for you; the exit code (4), `reason` (`invalid_input`) and JSON keys are unchanged
- **A flag or value from another tool gets a tip too:** `kill --port 3000` points at `proc kill :3000`, `kill -f node` at `--cmd`, `ps -ef` at `proc list`, `list --top 5` at `--limit 5`, `list --port 3000` at `proc on :3000`, and `top -o cpu` at `proc watch --sort cpu`. A flag with no meaning in proc (`ps -u root`) gets a plain error
- **Common macOS habits get the matching proc command,** including `top -o mem`, `ps -o ppid= -p 1234`, `pkill -9`, `kill -STOP`, `pgrep -fl`, `lsof -nP -iTCP:3000 -sTCP:LISTEN`, `lsof +D .` and `fuser <file>`
- **So do common Windows habits:** `taskkill /PID 1234 /F` says `proc kill 1234` (without `/F`, `proc stop 1234`), and `tasklist`, `Get-Process` and `Stop-Process` name the proc commands that do their job
- **A missing PID that could be a port says so:** `proc kill 3000`, and `stop`, `freeze`, `thaw`, `unstick`, `wait`, `watch`, `why`, `on` and `info`, add `3000 is a PID to proc; port 3000 is :3000, held by node (PID 4242): proc on :3000`. `proc free 3000` is still refused, and now says to write `proc free :3000`. The exit code (2 for a missing PID) and `reason` (`not_found`) are unchanged. **Library API:** `core::guesses` gains `free_takes_ports`, and `core` gains `with_hint`
- **`proc ps aux`, `list -p 3000` and `ports -l` now say how they were read.** `aux` is read as a name, with a note that `proc ps` already lists every process; an empty `--path` list says where it looked; and `ports -l` or `-e` says which ports it lists. Exit codes are unchanged. **Library API:** `core::guesses` gains `typed_verb`, `name_hint`, `value_note` and the `Typed::Name` rows, and `ProcError` gains `WithHint { error, hint }`, which exhaustive matches must handle
- **Only a real typo gets a "did you mean",** so `stat` no longer suggests `stop`, and a usage error prints the command's own `Usage:` line (`Usage: proc kill [OPTIONS] <TARGET>...`). Exit codes, `reason` and JSON keys are unchanged. **Library API:** new `proc_cli::core::guesses`
- **`proc stop --signal` takes the numbers 1, 2, 3, 6, 9 and 15 as well as names,** and a note says which signal a number is (`note: signal 9 is KILL; proc writes it --signal KILL`). Any other number exits 4 (`invalid_input`) and asks for the name (`--signal USR1`). On Windows `stop --signal` is still not supported. **Library API:** `proc_cli::core::shared_signal_name` names the six numbers
- **The agent skill asks before acting on a port alone.** It shows what holds the port and asks, unless you also described the process ("my dev server on 3000"). Nothing changed in proc
- **The project is named proc-cli, and `proc` is its command,** in the website, READMEs and docs. Package names and proc-cli's messages are unchanged, and the agent skill now says it requires proc-cli 2.4 or later. Nothing changed in proc
- **FreeBSD has proc-cli, as `sysutils/proc-cli`:** install it from a ports tree on the main branch now, or with `pkg install proc-cli` once FreeBSD builds the package. Nothing changed in proc
- **NixOS has proc-cli** in the nixos-unstable channel. Nothing changed in proc
- **The nixpkgs package installs a man page per command** (`man proc-kill`) in nixpkgs-unstable; NixOS 26.11 has 2.5.0 with `man proc` only. The install page now says which pages each Nix install has. Nothing changed in proc
- **The website's header stays at the top of the screen;** on a phone it slides away as you scroll down and returns when you scroll up. Nothing changed in proc
- **Links to proc-cli.com show a share image,** and search results get better descriptions of command pages and posts. Nothing changed in proc
- **The Mac force-quit post now covers stopping a command in Terminal** (Control-C, Command-Period, Control-\ and Control-Z) and Activity Monitor's Stop button, the Mac's "End Task". Nothing changed in proc
- **The next major release is 3.0.0, with no date set.** It makes the changes listed under Deprecated; 2.x releases that only add can come before it. Nothing changed in proc
- **Release, evaluation and test tooling:** scripts that check what each install channel offers and count downloads, agent skill evaluations, FreeBSD, NetBSD and winget release fixes, a docs.rs build check, test fixes, and updates to the Docker base image and build tools. Nothing changed in proc

### Deprecated

- **Four short flags and one exit code change in 3.0.0.** All work as before throughout 2.x. The four flags print a `note:` naming what to write, with your own value (stderr, never with `--json`):
  - **`-n` in `watch`, `top` and `wait`:** write `--interval`. In 3.0.0 `-n` means `--limit`, as in `list`, and the interval has no short letter
  - **`-l` in `watch`, `top` and `w`:** write `--limit`. 3.0.0 stops using `-l` for it
  - **`ports -l`:** write `--local`. 3.0.0 stops using `-l` for it
  - **`list -p` and `ps -p`:** write `--path`. 3.0.0 stops using `-p` for it, and a `--path` that does not exist will exit 4, as `--in` does. For a PID, use `proc info 3000`
  - **`proc list <name>` that matches nothing:** exits 0 today and will exit 2

### Removed

- **The Nix flake no longer builds for Intel Macs.** `nix profile install github:yazeed/proc-cli/v2.5.0` keeps working; get later versions from Homebrew, the release binary, PyPI, npm or cargo. Nothing changed in proc

### Fixed

- **Control characters in a word you type are written out, not sent to your terminal:** messages show `No process found matching 'a\x1b[31mb'`. JSON keeps the word as typed in `not_found`, and exit codes and `reason` values are unchanged. **Library API:** `ProcError`'s messages escape, while its variants still hold the word as typed
- **`kill -s HUP 1234` no longer tells you to run `proc kill 1234`,** which would send KILL. STOP and CONT now name `proc freeze` and `proc thaw`, TERM names `proc stop`, and other signals get no tip. `netstat -nr`, `netstat -L` and `netstat -s` no longer point at `proc ports`
- **Windows: a process whose parent had exited is no longer shown under an unrelated newer process** that reused the parent's PID, in `tree`, `why`, the card, the tables or `--parent`. It now has no `parent_pid` or `parent_name`
- **The command links on [proc-cli.com/commands](https://proc-cli.com/commands) open each command's page** instead of "page not found". Nothing changed in proc

### Security

- **serde_json is updated to 1.0.157,** fixing [RUSTSEC-2026-0649](https://rustsec.org/advisories/RUSTSEC-2026-0649) and [RUSTSEC-2026-0650](https://rustsec.org/advisories/RUSTSEC-2026-0650). proc only writes JSON, so neither reached anyone running it

## [2.5.0] - 2026-11-17

### Added

- **`proc for <dir> --recursive` (`-r`) finds what keeps a directory or mount busy** (`umount`'s "target is busy"): every process with a file open anywhere below it, working in it or running a program from it. On FreeBSD and NetBSD it works on a mount point, and any other directory exits 4 (`not_supported`). JSON is unchanged
- **Each command's `--help` ends with two examples and a link to its page,** and for `wait` and the commands that change processes, what each exit code means
- **A man page for each command: `man proc-kill`.** `proc manpage --dir <dir>` writes them all, and `proc manpage` alone still prints `proc.1`. The `.deb` and `.rpm` files, the apt repository, the Ubuntu PPA, COPR, the Nix flake and FreeBSD install them from this release; pkgsrc from its next update, and nixpkgs installs `proc.1` alone for now
- **Install from nixpkgs: `nix profile install nixpkgs#proc-cli`** or `nix run nixpkgs#proc-cli`, on Linux and Apple-silicon Macs; NixOS gets `pkgs.proc-cli` with nixos-unstable and 26.11. Nothing changed in proc
- **The website shows everything proc can do.** [The commands page](https://proc-cli.com/commands) has the filters, options, platforms and exit codes, a new [Messages page](https://proc-cli.com/commands/messages) says what each warning and error means and what to do, and the site has a sitemap and its own 404 page. Nothing changed in proc
- **The agent reference says what each flag accepts, what each command prints when nothing matches, and what a release may change:** within 2.x JSON keys are only added, and an exit code changes only to fix a wrong answer. The agent skill's exit table now covers `permission_denied` and `system_error`. Nothing changed in proc
- **Blog post: [why AI agents trip over lsof, kill and pkill](https://proc-cli.com/posts/why-agents-trip-over-kill-lsof-pkill/).** What goes wrong when an agent stops a server or frees a port with the usual tools, and what proc does instead. Nothing changed in proc
- **Blog post: [how to kill a process in Linux](https://proc-cli.com/posts/kill-process-linux/).** By PID or name, from the system monitors, one that keeps coming back, and why `kill -9` sometimes does nothing. Nothing changed in proc
- **Blog post: [how to check open ports on Linux, Mac and Windows](https://proc-cli.com/posts/check-open-ports-linux-mac-windows/).** One command per system, and how to tell whether a port is open to this machine only or to the network. Nothing changed in proc
- **Blog post: [umount: target is busy (device or resource busy)](https://proc-cli.com/posts/device-or-resource-busy-target-is-busy/).** How to find what holds a mount or file and release it. Nothing changed in proc
- **Blog post: [how to force quit an app or kill a process on a Mac](https://proc-cli.com/posts/force-quit-kill-process-mac/).** Force Quit, Activity Monitor, Terminal, and what to do when Force Quit doesn't work. Nothing changed in proc

### Changed

- **A kill the system refuses says why:** `Signal failed: EPERM: Operation not permitted` instead of `Signal failed: Failed to kill process 123`, or on Windows `taskkill`'s reason, such as `Access is denied`. A process that ends before the signal is `not found`. The exit code is unchanged (1)
- **A name that's only in command lines gets the same answer from every command,** including `list` and `watch`, which gave no hint:

  ```
  No process found matching 'my-app-server'
    6 processes have 'my-app-server' in their command line (add --cmd to match those)
    Try: proc by my-app-server --cmd to see them
  ```

  `list` and `watch` still exit 0. Exit codes, JSON keys and `reason` are unchanged; the JSON `error` text of `kill`, `stop`, `freeze`, `thaw`, `unstick` and `wait` gains the two lines
- **`unstick` reports a failure as `"outcome": "failed"`, with the reason in `error`,** like every other command; the reason used to be inside `outcome`, after `failed: `. **This changes a JSON value in a minor release:** a script that read the reason after `failed: ` reads `error` instead. A check that `outcome` starts with `failed` still works, and `failed_count` and the human output are unchanged
- **`proc watch <pid>` exits 2 when nothing holds the PID,** instead of streaming empty frames until stopped: `reason: "not_found"`, or `"ruled_out"` with `ruled_out_by` when `--in` or `--by` rules out every PID. A name or a port is still watched until something matches
- **When every target is missing, the JSON error lists them in `not_found`,** so a script no longer has to parse `error`. The message, `reason` and exit code are unchanged. **Library API:** `ProcError::NoneFound` is new (exhaustive matches must handle it), with `ProcError::not_found()`, and `nothing_resolved` takes the targets as a slice (`&self.target`) instead of a joined string
- **A number in the wrong form says what to write instead,** such as `whole seconds only: write 60 for 1m` or `can't be negative: use 0 or more whole seconds`. `--min-cpu` and `--min-mem` now refuse `nan` and `inf`. It still exits 4 (`invalid_input`). **Library API:** new `proc_cli::core::values`
- **`unstick` and `wait -v` show the same process table as other commands,** and answering no prints `Cancelled` everywhere, including `free` and `unstick`, which printed `Aborted`. The JSON is unchanged
- **A card the system shows only in part says how to see the rest:** another user's process on macOS ends with `Try: sudo proc info 1 to see the rest`, in `on`, `info`, `why` and `for`. The JSON is unchanged
- **`proc -h` and `proc --help` now name `completions` and `manpage`,** in a `Setup:` section
- **Every command page has the same order,** with sample output, its JSON shape and what happens when nothing matches. Nothing changed in proc
- **The skill page says in plain words what the skill changes in your agent,** and when the agent asks you first. Nothing changed in proc
- **The zombie, orphan and stuck processes post [answers first](https://proc-cli.com/posts/zombie-orphan-stuck-processes-guide/),** and covers the processes an editor leaves behind. Nothing changed in proc
- **The ["address already in use" post](https://proc-cli.com/posts/eaddrinuse-address-already-in-use-fix/) covers every stack** and corrects macOS: with `SO_REUSEADDR`, binding `0.0.0.0:3000` can succeed beside `127.0.0.1:3000`, and `localhost` keeps reaching the old server. Nothing changed in proc
- **The [kill vs pkill vs killall post](https://proc-cli.com/posts/kill-vs-pkill-vs-killall/) says which to use when,** why `pkill` matches nothing or too much, and the Windows equivalents. Nothing changed in proc
- **The post on [finding and killing a process on a port](https://proc-cli.com/posts/find-kill-process-on-port-macos-linux/) now covers Windows** and opens with the commands for each system. Nothing changed in proc
- **Dependency updates:** patch releases of `clap`, `clap_complete`, `clap_derive`, `clap_lex`, `nix`, `mio` and `errno`
- **Release and test tooling:** the winget submission now follows each release, the nixpkgs update steps changed, checks that the docs list every command, flag, exit code and `reason`, build tool and Docker base image updates, and test and coverage fixes, including for Rust 1.100. Nothing changed in proc

### Deprecated

- **2.5.0 is the last release the Nix flake builds on Intel Macs.** `github:yazeed/proc-cli/v2.5.0` stays their last flake install; get later versions from Homebrew, the release binary, PyPI, npm or cargo. Nothing changed in proc

### Fixed

- **A program proc can't start is now named,** as in `Failed to run taskkill: ...`
- **The Nix flake builds on Intel Macs again:** `nix run github:yazeed/proc-cli` had failed there. Nothing changed in proc
- **The README's Nix install command installs a release,** not unreleased code. Nothing changed in proc
- **The apt repository updates with each release** instead of keeping the previous version. Nothing changed in proc
- **The website's commands read in full on a phone,** wrapping instead of being cut off, and seven commands in two posts' tables that failed when copied now work. Nothing changed in proc
- **The docs now match what proc does.** `orphans` lists every process whose parent is PID 1, including ordinary macOS apps, so narrow it with `--in` or `--by`; `free` sends SIGTERM, then SIGKILL after up to 5 seconds; `unstick`'s SIGINT ends most programs; and `in` and `--in` include every folder below. Exit codes, `not_found`, what the skill requires (proc 2.4) and other details are corrected too. Nothing changed in proc

## [2.4.0] - 2026-11-11

### Added

- **Install on NetBSD from pkgsrc: `sysutils/proc-cli`.** The README and the install page name the package. Nothing changed in proc

### Changed

- **A name that matches a process proc runs under (its shell, the agent that ran it) now says so,** instead of leaving it out without a word. From zsh, `proc by zsh` listed every zsh but your own, and over ssh `proc by sshd` found no sshd. proc itself is still never a match.
  - The commands that only read (`by`, `list`, `in`, `info`, `why`, `on`, `tree`, `watch`) list it and add `ℹ Includes zsh (PID 81340), which runs this proc`.
  - `--cmd`, the commands that act (`kill`, `stop`, `freeze`, `thaw`, `unstick`) and `wait` leave it out and say `⚠ Left out: zsh (PID 81340), which runs this proc`.
  - When every match was left out, the error is exit 2, `reason: "ruled_out"`: `sshd (PID 1329) matches 'sshd', but proc runs under it, so it's left out` (it was `No process found matching 'sshd'`), and `wait` returns at once.
  - In JSON, such a process has `"runs_proc": true`, and a result that left processes out has `left_out`, `[{"pid", "name"}]`. Both keys are added; nothing else changes.

  `unstick` with targets that match nothing now answers as `kill` does, not always `No process found`. **Library API:** `Process` gains the public field `runs_proc` and `Resolved` gains `left_out` and `included` (struct literals need them); `ProcError::AncestorsOnly` is new (exhaustive matches must handle it); `nothing_resolved` takes the left-out processes as a third argument; `Ancestor`, `Ancestors`, `NameLookup`, `Process::lookup_name`, `proc_cli::core::lookup_target`, `ProcError::left_out`, `Printer::with_left_out` and `Printer::note` are new; `resolve_targets_excluding_self` leaves such a process out and `resolve_targets` keeps it, marked
- **The Docker image is a static binary on distroless (`gcr.io/distroless/static-debian13`),** with no shell and no package manager, instead of Debian. The documented `docker run` works as before, on linux/amd64 and linux/arm64. **What changes:** you can't `docker exec` a shell into it, use `--entrypoint sh`, or `apt-get` in an image built `FROM` it; `COPY --from=yazeed/proc-cli /usr/local/bin/proc` now works in any Linux image. With `--pid=host`, host users other than root show as their number
- **Building proc-cli on a system it doesn't support says so:** "proc supports macOS, Linux, Windows, FreeBSD and NetBSD, and this system is not one of them", instead of a compile error that named no cause
- **Release tooling:** pinned build actions and base images, and package files for each release built and committed before and after the tag. Nothing changed in proc

### Fixed

- **`proc for` finds open files on Linux without lsof,** in the Docker image, minimal containers and servers, by reading `/proc` itself; it used to say "No process found". On macOS, FreeBSD and NetBSD, a missing `lsof` or `fstat` is now an error that names it, exit 4 (`not_supported`), not an empty answer
- **A port another user's process holds is in use, not "not found".** As a user other than root, `proc on :80` with root's nginx on port 80 said "No process listening on port 80" (exit 2), and `proc free :80` called the port free. It now says "Port 80 is in use, but proc can't see which process holds it: it belongs to another user", exit 3, `reason: "permission_denied"`; run `sudo proc <command>` to see it. On FreeBSD and NetBSD set to hide other users' sockets (`security.bsd.see_other_uids=0`, `security.curtain=1`), proc says it can't tell: "proc can't tell whether port 22 is in use: this system hides other users' sockets (security.bsd.see_other_uids=0)", exit 3. A port nobody holds is exit 2 as before, and Windows is unchanged. **This changes an exit code in a minor release:** a script that read exit 2 as "the port is free" for such a port now gets 3. **Library API:** `ProcError::PortUnseen(UnseenPort)` is new (exhaustive matches must handle it), with `proc_cli::core::UnseenPort` and `proc_cli::core::Unseen`; `PortInfo::holders_seen`, `PortInfo::unseen` and `proc_cli::core::nothing_resolved` are new, and `Resolved` gains `unseen` (struct literals need it)
- **`proc ports` says which ports it leaves out:** `⚠ 2 ports in use by other users' processes, which proc can't see: 22, 80 (run with sudo to see them)`, and the JSON gains `unseen_ports` (`[]` for none). The line is left out with `--by`, `--in`, `--exposed` or `--local`. On FreeBSD and NetBSD set to hide other users' sockets, a line says the list has only your own processes' ports, with `hidden_by` in the JSON. **Library API:** `PortInfo::listening_unseen` is new
- **`proc ports` on Windows names every holder,** instead of "unknown" for most rows
- **On FreeBSD and NetBSD a daemon that rewrites its title is named after its program,** so sshd is `sshd`, not `sshd [listener] 0 of 10-100 startups`, and `proc by sshd` finds it
- **The documented `docker run` finds other users' processes.** It now adds `--cap-add SYS_PTRACE --security-opt apparmor=unconfined`; without them `proc on :4799` said "No process listening on port 4799" while a dev server held it. Nothing changed in proc
- **`proc for .` no longer lists proc itself**
- **The apt repository gets each release's packages;** on 2.3.0 it kept listing 2.2.0. Nothing changed in proc
- **Release and test tooling:** the FreeBSD and pkgsrc release builds, and two tests that failed on a busy machine. Nothing changed in proc

### Security

- **The install script checks what it downloads:** `install.sh` compares the binary's SHA-256 with the release's `checksums.txt` and installs nothing on a mismatch or a missing entry. It also no longer fails on busy shared networks, where GitHub's API limits requests. It applies to every install since it was pushed, not only from 2.4.0

## [2.3.0] - 2026-11-03

### Added

- **Every port in JSON says whether it is reachable from the network.** Each port object (as in `ports` and `on <pid>`) gains `exposure`: `"local"` when it is bound to loopback only (`127.0.0.1`, `::1`), `"exposed"` for any other address or no known address. **Library API:** `PortInfo::exposure()` returns the new `Exposure` enum (`Local` or `Exposed`), and `PortInfo::exposure_words()` returns the words people read
- **`proc on` reports the connections to a port.** Only keys are added:
  - `proc on :3000 --json` gains `exposure` (next to `address`, the first holder's) and `connections`: `total`, `by_state` (`established`, `close_wait`, `time_wait` and so on) and `peers`, each with `holder_pid`, `state`, `remote_address`, `remote_port` and, for a client on this machine, `peer` (`pid`, `name`). `peers` lists 50 at most, and `peers_truncated` says it was cut
  - Each port object of `on <pid>`, `on <name>` and several targets gains `connections` with `total` and `by_state` only, counting that process's own sockets. A port with none has `total: 0`; FreeBSD and NetBSD leave the key out

  **Library API:** `proc_cli::core::connections` is new, with `connections_to(port, holders, peer_limit)` (pass every holder of the port), `connections_for(ports, peer_limit)`, `Connections`, `Peer` and `PeerProcess`
- **Three more process statuses: `idle`, `starting` and `disk_wait`,** which all read `unknown` before (the card shows `Status: idle`, `starting`, `disk wait`). `idle` is a Linux idle kernel thread, `starting` a process still being created (macOS, FreeBSD, NetBSD) and `disk_wait` a Linux process in uninterruptible sleep, which `proc stuck` still treats as blocked. **A script that matched `"unknown"` for such a process now sees `"idle"`, `"starting"` or `"disk_wait"`.** `--status` takes `idle`, `starting` and `disk-wait` (or `disk_wait`) on `list`, `by`, `in`, `for` and `tree`. **Library API:** `ProcessStatus` and `StatusFilter` each gain `Idle`, `Starting` and `DiskWait`, which exhaustive matches must handle
- **A process's JSON names its parent, counts its children and gives its CPU time and open files:** `parent_name`, `child_count` (`0` for none; proc itself isn't counted), `cpu_time_secs` and `open_files`, in every command that prints a process. A value the OS does not give is an absent key, never `null`: for example, `open_files` is absent on Windows and on NetBSD without procfs, `open_files` and `cpu_time_secs` for another user's process on macOS, and `parent_name` when the parent has exited. **Library API:** `proc_cli::core::Process` has the same four new public fields, which struct literals need
- **`tree`, `why`, `wait` and `unstick` return whole process objects in JSON.** Every key they had stays as it was, and the fields they lacked are added after them (`user`, `exe_path`, `start_time` and the rest), absent where the OS gives no value. A `wait` process that exited carries the last reading proc had of it
- **JSON uses one set of names across commands.** A list's key says what is in it, a count is `count`, `<list>_count` or `<outcome>_count`, and a duration ends in `_secs`. New keys are added after the existing ones and every old key keeps working in 2.x:
  - The receipts of `kill`, `stop`, `freeze`, `thaw`, `stuck --kill` and `orphans --kill` (`--yes --json`) gain `count` and `processes`: every process acted on, in the preview's order, each with `outcome` (`"succeeded"` or `"failed"`, and `error` on a failure)
  - `free` gains `processes` (the holders it stopped, each with `outcome`) and `count`
  - `info` gains `count`; `wait` gains `count`, `elapsed_secs`, `targets` (a list, as typed) and `exited[].exited_after_secs`
  - `unstick` gains `count`, `recovered_count`, `not_stuck_count`, `still_stuck_count`, `terminated_count` and `failed_count`

  `succeeded`, `failed`, `succeeded_count`, `failed_count` and `results` stay, and a port row keeps `process_name` and `pid`. [reference.md](https://github.com/yazeed/proc-cli/blob/main/skills/proc-cli/reference.md) has every shape. **Library API:** new `Printer::with_processes(&[Process])`
- **Install and update with apt on Debian and Ubuntu, from https://proc-cli.com/apt.** The repository has x86_64 and ARM64 packages, signed with key `19AD 1FFA 67E9 0A13 9579 7473 DC42 B7C2 51B0 33F3`; add it once ([the commands](https://proc-cli.com/apt/)) and `apt upgrade` keeps proc current. Nothing changed in proc
- **Install on Ubuntu from `ppa:yazeedaloyoun/proc-cli`,** for Ubuntu 22.04, 24.04, 26.04 and 26.10 on amd64 and arm64. Nothing changed in proc
- **Install on Fedora, RHEL and its rebuilds, and Amazon Linux from COPR: `dnf copr enable yazeed/proc-cli`.** It covers Fedora 43, 44, 45 and rawhide, EPEL 9 and 10 (RHEL, AlmaLinux, Rocky) and Amazon Linux 2023, on x86_64 and ARM64. Nothing changed in proc
- **Install from PyPI: `pip install proc-cli`, `pipx install proc-cli` or `uv tool install proc-cli`, from 2.3.0.** The wheels hold the same binaries as the GitHub release, for macOS (Apple silicon and Intel), Linux (x86_64 and ARM64, Alpine too) and Windows (x86_64). Nothing changed in proc
- **winget is on the way: `winget install yazeed.proc-cli`.** The first version is submitted and waits for a moderator; it can't be installed until it is accepted. Nothing changed in proc
- **A FreeBSD port, `sysutils/proc-cli`, is packaged** and goes through FreeBSD's review before it is published. Nothing changed in proc

### Changed

- **`proc on` shows the same card for a process, by port, PID or name.** It has `Process:`, `Command:`, `Directory:`, `Path:`, `User:`, `Parent:`, `Status:`, `Resources:`, `Started:` (with uptime, replacing `Uptime:`), `Children:`, `Listening:` and `Connections:` (a count by state, then 5 peers and `… and N more (-v for all)`). A line is left out when the OS does not give the value.
  - The headline is `✓ Port 3000 is used by 1 process` (or `by 2 processes`, adding `, reachable from this machine only` or `, reachable from the network` when every holder is bound alike), `✓ node (PID 1234)`, or `✓ 2 processes named 'node'` (`matching` with `--cmd`)
  - A process that listens on nothing shows `Listening: none`
  - `-v` prints every value whole and every connection

  Exit codes and `reason` values are unchanged, and JSON only gains keys. **Library API:** `proc_cli::ui::card` is new, with `write_card`, `CardPort` and `CardOptions`
- **`proc info`, `proc for` (one hit) and `proc why` print that card too.** `info` starts with `✓ python3 (PID 39158)` (it was `✓ Process 39158`), `for` keeps `✓ Found 1 process for ./server` above the card, and `why` prints it under the ancestry chain, without the old `dir: <cwd>` line. Several hits in `for` keep the table.
  - `why <pid>` now takes about 0.2 s longer, to read CPU
  - `proc info --json` gives each process `ports`, each with `exposure` and `connections`, or an empty list
  - Where the OS gives no port table (for example macOS without `lsof` on the PATH), `Listening:`, `Connections:` and the `ports` key are left out
- **Every process table has the same columns: `PID NAME USER CPU% MEM UPTIME COMMAND`.** This covers `list`, `by`, `in`, `for`, `orphans`, `stuck`, `watch` and the lists before `--dry-run` and `[y/N]`. UPTIME shows at any terminal width, COMMAND is the whole command line, cut with `…`, and a value proc cannot read is `-`.
  - `--in` adds DIR as the second column
  - `-v` adds `PPID STATUS DIR` and cuts nothing; the block under each process and its `exe:` line are gone (the path is in `proc info`)
  - `--wide` prints the directory and command whole, and `watch` without a terminal now takes `--wide` and `--in`
  - Before a `--dry-run` or a question, the command line is printed whole, also for `kill`, `stop`, `freeze`, `thaw` and `free`

  JSON is unchanged. **Library API:** `proc_cli::ui::table` is new (`process_table`, `TableLayout`, `Screen`), `Printer` gains `scoped_to_dir` and `print_processes_to_approve`, and `process_table_budget` and `ProcessTableBudget` are deprecated and removed in 3.0
- **`proc ports` shows what each listener is: `PORT PROTO ADDRESS EXPOSURE PID NAME UPTIME COMMAND`.** EXPOSURE is `local` or `exposed`; `-v` adds `USER MEM` and `PATH` and cuts nothing (the `↳` path line is gone); an unknown value is `-`, including a missing address that was `*`.

  In JSON each port gains `command`, `user`, `uptime_secs` and `memory_mb`, and with `-v` `connections` (`total` and `by_state`). Nothing is renamed or removed. **Library API:** new `Process::find_by_pids(&[u32])`, `port_table` and `PortRow`
- **The agent skill decides by `reason` and `ruled_out_by`, not by the message text,** after a guarded `stop` or `kill` exits 2: `not_found` means the PID is gone; `ruled_out` means a guard such as `["--start-time"]` or `["--by"]` rules out the process that holds it. It also describes the new process keys and the card. Nothing changed in proc
- **The agent skill is stricter about what it acts on and reports.** It verifies with `proc info` before saying a process is gone, stops a server's children before the parent and checks the port, and answers reachability from `exposure`. On exit 4 with `needs_confirmation`, a preview of exactly the PID you named, matching what you described, counts as approval to re-run with `--yes`; a process you only described is shown to you first. Nothing changed in proc
- **`proc on <pid>` and the new card are in the docs,** including the README, the website, the PyPI page and the Rust docs, and `proc in --help` no longer says `-v` adds DIR
- **[PHILOSOPHY.md](https://github.com/yazeed/proc-cli/blob/main/PHILOSOPHY.md) names proc's two readers:** people, who get the default output, and programs, which get `--json`. Nothing changed in proc
- **PHILOSOPHY.md says what fast means and how other tools' habits fit "Easy to Remember":** one obvious spelling per intent, with those habits kept working. Nothing changed in proc
- **The install docs list every channel by system,** with who maintains it and how it updates. Nothing changed in proc
- **Long lines in the website's code blocks show that they continue,** with a soft glow and a thin scrollbar. Nothing changed in proc
- **Release and test tooling:** a release stops before publishing if a credential is invalid or expired, and fixes for tests on FreeBSD, NetBSD and macOS. Nothing changed in proc

### Deprecated

These names stay in the JSON through 2.x, with the same value, and are removed in 3.0. Use the new name beside each.

- **`info`:** `found_count`, use `count`.
- **`wait`:** `initial_count`, use `count`; `elapsed_seconds`, use `elapsed_secs`; `exited[].exited_after_seconds`, use `exited[].exited_after_secs`; `target` (every target joined by a space), use `targets` (a list).
- **`unstick`:** the bare numbers `found`, `recovered`, `not_stuck`, `still_stuck`, `terminated` and `failed`, use `count`, `recovered_count`, `not_stuck_count`, `still_stuck_count`, `terminated_count` and `failed_count`. `failed` is a number here and a list in the receipts of the other commands; `failed_count` is the same name everywhere.

### Fixed

- **On macOS, a zombie process is found by PID.** `proc list` showed it, but `info`, `on`, `why` and `tree` said `not_found` (exit 2) and `watch` missed it. Now they show it with status `zombie`, `wait` counts it as exited (exit 0), and `kill`, `stop`, `freeze` and `thaw` succeed on it (changing nothing), as on Linux
- **A process proc cannot read, such as another user's, no longer shows made-up values** like `Status: unknown`, `0.0% CPU, 0KB` or `Listening: none`. The card leaves those lines out, the tables show `-`, and `proc info --json` leaves out `ports`. JSON keys that 2.2.0 had keep their values, so read `status: "unknown"` as unknown, and an empty `ports` for another user's process (when not root) as not seen
- **`tree` and `wait -v` leave out CPU and memory for a process proc could not read,** instead of `0.0% 0KB`: `launchd [1]`, `-> launchd [PID 1]`. JSON is unchanged
- **The same process has one name in every view.** On macOS, `proc ports` and `proc on :port` could say `python3.14` where `list`, `by` and `on <pid>` said `python3`, so a name copied from `ports` did not match `by`
- **`proc info --json` says `reason: "not_found"` when nothing matched,** and gains `error` and `exit_code` like the other commands' errors. `found_count: 0`, `not_found` and exit 2 are unchanged
- **The README names the AUR's current packages, `proc-cli-bin` (the release binary) and `proc-cli` (built from source).** If you use `yay -S proc-bin` or `yay -S proc`, switch: those stayed at 2.1.1 with no maintainer. Nothing changed in proc

## [2.2.0] - 2026-11-01

### Added

- **proc-cli runs on FreeBSD and NetBSD.** Each release has x86_64 binaries (`proc-freebsd-x86_64` and `proc-netbsd-x86_64`, also as `.tar.gz`), which the install script, npm and `cargo binstall` download; on other CPUs, `cargo install proc-cli` builds it. Nothing else is needed: ports come from `sockstat` and open files (for `proc for`) from `fstat`, both in the base system. On both, `proc in` a deleted directory exits 4
- **`.deb` and `.rpm` packages on each release:** `sudo apt install ./proc-cli_X.Y.Z_amd64.deb` or `sudo dnf install ./proc-cli-X.Y.Z-1.x86_64.rpm` (ARM64: `proc-cli_X.Y.Z_arm64.deb`, `proc-cli-X.Y.Z-1.aarch64.rpm`). They install `/usr/bin/proc` with no dependencies, the man page and the bash, fish and zsh completions. They are unsigned release files, not a repository, so they never update themselves. Nothing changed in proc
- **Blog post: [what's new in proc 2](https://proc-cli.com/posts/whats-new-in-proc-2/),** with what to check when upgrading from 1.x. Nothing changed in proc

### Changed

- **The install script runs under plain `sh`,** so `curl -fsSL …/install.sh | sh` works, and `| bash` still does. It installs on x86_64 BSD, where it used to stop at "Unsupported operating system"; on an ARM CPU it says to run `cargo install proc-cli`

### Fixed

- **A signal never goes to a process whose start time can't be read.** If a PID passed to a process proc can't read (on macOS, another user's) between the lookup and the signal, `kill`, `stop`, `freeze`, `thaw` or `unstick` could signal it. Now the target is reported gone and gets no signal
- **`nix build` and `nix run github:yazeed/proc-cli` work on macOS with Nix's sandbox on.** Nothing changed in proc

## [2.1.1] - 2026-10-30

### Fixed

- **A service account's processes show its name, not a number.** On Linux, `user` was the numeric user ID for accounts whose shell is `/bin/false` and for user IDs from 65536 up; proc now shows the name, as `ps` does
- **Installing with Nix no longer fails at random while running the tests.** Nothing changed in proc

## [2.1.0] - 2026-10-30

### Added

- **`--start-time` acts on a PID only while it belongs to the process you saw,** because the OS gives an exited process's PID to a new one. Pass the `start_time` from the process's JSON: for example, `proc stop 1234 --start-time 1700000000 --yes` acts only if PID 1234's process started then (to the second), and otherwise exits 2 with `(ruled out by --start-time 1700000000)`.
  - It works on `kill`, `stop`, `freeze`, `thaw`, `wait`, `info` and `unstick`, with one PID target (anything else is exit 4)
  - A process whose start time can't be read (on macOS, another user's) is ruled out
  - A guard error names only the guards that ruled the process out

  **Library API:** `guard_targets` takes a `Guards` (`in_dir`, `by_name`, `start_time`), and the seven commands' structs have a `start_time` field
- **Nix is a checked install method:** `nix run github:yazeed/proc-cli` runs proc without installing it, and `nix profile install github:yazeed/proc-cli` installs it with its man page and bash, zsh and fish completions, on Linux and macOS, Intel and Apple silicon. The package is `proc-cli` and the program `proc`; `nix run nixpkgs#proc-cli` is still to come. Nothing changed in proc

### Changed

- **Every JSON error says why in `reason`,** not only exit 4:
  - exit 1: `system_error`
  - exit 2: `not_found`, `command_line_only` (the name is only in command lines; `--cmd` would match) or `ruled_out`
  - exit 3: `permission_denied`
  - exit 4: `invalid_input`, `needs_confirmation` or `not_supported`, as before

  A `ruled_out` error also has `ruled_out_by`, the flags of the guards that ruled the process out (`["--start-time"]`), and its text names them with their values on every command; `on` could say "not in specified directory" when `--by` was what failed. A result that did not fully succeed (`failed` entries, `freed: false`, a `wait` that timed out) is not an error and has no `reason`. **Library API:** `ProcError::reason()` returns a reason for every error except `Reported`; new constants `REASON_SYSTEM_ERROR`, `REASON_NOT_FOUND`, `REASON_COMMAND_LINE_ONLY`, `REASON_RULED_OUT` and `REASON_PERMISSION_DENIED`; `ProcError::FilteredOut` has `ruled_out_by: Vec<(String, String)>` in place of `reason: String`, and `ProcError::ruled_out_by()` returns its flags; `proc_cli::core::ruled_out_by` is new; `ProcessGone` exits 2
- **A port whose holders all ended while proc was looking them up is exit 2 (`not_found`),** not exit 1
- **The agent skill checks a guard's exit 2:** a plain not-found means the PID is gone, while "ruled out by" means a process holds it, so the agent checks it with `proc info`. Nothing changed in proc
- **The agent skill searches a name across the whole machine first,** tells you how many processes match, and adds `--in=<dir>` only once you name the directory. Nothing changed in proc
- **The agent skill's install line no longer tells an agent to run a raw URL;** the README has Scoop and the other methods. Nothing changed in proc
- **The website's changelog carries each release's notes from CHANGELOG.md.** Nothing changed in proc
- **The README lists the AUR's `proc` package (built from source, `yay -S proc`) next to `proc-bin`.** Nothing changed in proc
- **Package listings are easier to find:** crates.io, npm, Homebrew and Scoop link to https://proc-cli.com, and search keywords include `lsof` and `eaddrinuse`. Nothing changed in proc

### Fixed

- **A guard that rules out the target says so.** `proc stop 1234 --by node --yes` on a live process that isn't `node` said `No process found matching '1234'`, as if the PID were gone. It now says `No process found matching '1234' (ruled out by --by node)` (or names `--in <dir>`, or both), and is still exit 2. This covers `kill`, `stop`, `freeze`, `thaw`, `wait`, `info` and `unstick`; `on` and `tree` name the guard instead of `(no matches with specified filters)`. `info` used to print an empty document (`found_count: 0`, `not_found: []`) and now prints this error
- **Windows: proc.exe no longer needs the Visual C++ runtime,** so the binary from Scoop, npm and GitHub Releases starts on machines without the Visual C++ Redistributable
- **`man proc` shows a clean title line with the version,** without the URL and licence under it, in the page `proc manpage` prints and the Nix package installs

## [2.0.2] - 2026-10-30

### Changed

- **A mistyped subcommand or value names the closest ones.** `proc kil` ends with `tip: did you mean 'kill'?` (in JSON, a `\n  Try: did you mean ...` line), with three suggestions at most, closest first (`proc fre`: `'free' or 'freeze' or 'for'`)
- **Building from source needs Rust 1.88 or later,** and an older toolchain now says so instead of failing inside a dependency
- **The agent skill records a process's `start_time` with its PID and checks it before acting later,** decides on structured fields rather than text, and uses the words people search skills.sh with. Nothing changed in proc
- **The README starts with the install line and a demo,** then what a command replaces and the safety rules, and six false or outdated claims are fixed. Nothing changed in proc
- **Release tooling:** releases are checked with the current stable Rust and with 1.88. Nothing changed in proc

### Fixed

- **A closed pipe no longer crashes proc (exit 101).** `proc list | head -n1` (and `completions` or `manpage` piped the same way) ends quietly with the command's own exit code, so a `kill --yes` piped to a closed reader reports its real result (0 if it worked, 2 if not found).
  - `--help`, `-h` and `--version` into a closed pipe exit 0 quietly
  - Any other write error (a full disk, a file size limit) is exit 1 with `proc: cannot write to stdout: ...`, also for `--help` and `--version`, which exited 0; a command that already failed keeps its own exit code

  **Library API:** `proc_cli::ui::out` is new, with the macros `out_print!`, `out_println!`, `err_print!` and `err_println!`
- **A value with a line break no longer cuts the JSON error short**
- **A usage error in JSON carries the whole message,** including the missing argument or the allowed values: `the following required arguments were not provided: <TARGET>...`, `invalid value 'bogus' for '--sort <SORT>' [possible values: cpu, mem, pid, name]`
- **A missing target next to `--by` or `--in` says what the filter does:** `kill needs at least one target; --by filters the targets, it doesn't select them`
- **An argument that is not UTF-8 is exit 4 (`invalid_input`), not a crash (exit 101):** `argument '\u{fffd}' is not valid UTF-8; proc takes its arguments as UTF-8`
- **The message for a missing `--yes` no longer starts with `Invalid input:`.** It reads `stop changes processes, so it needs --yes, with --json too (or --dry-run to preview)`; `reason` and the exit code are unchanged. **Library API:** the `Display` of `ProcError::ConfirmationRequired` is now just its message
- **A signal no longer leaves the terminal in raw mode,** whether it is `kill -TERM` on `proc watch`, a closed pane, or `Ctrl+C` at a `[y/N]` prompt. proc restores the terminal and ends by that signal: a shell shows 130 (SIGINT, Ctrl+C), 143 (SIGTERM), 129 (SIGHUP) or 131 (SIGQUIT), and Ctrl+C stops a script's loop. On Windows it exits 130. An unanswered prompt changes nothing
- **Windows: `proc for`, `proc on <name>`, `proc why --json` and `proc ports --in` are much faster**
- **The npm launcher ends the way proc did:** when a signal ends proc, `npx proc-cli` ends by the same signal instead of exiting 1
- **A prompt always shows what you would approve.** With stdout in a file or closed pipe (`proc kill node > log`), you were asked about processes you couldn't see. The list now goes to stderr beside the question when stdout isn't a terminal; if it can't be written, nothing is asked or changed (exit 4, `needs_confirmation`). This applies to `kill`, `stop`, `freeze`, `thaw`, `free`, `unstick`, `stuck --kill` and `orphans --kill`
- **`proc watch --json` stops when its reader leaves:** at once on Linux and macOS, at the next refresh on Windows. `proc wait` still waits, because its exit code is its result
- **`proc watch` without a terminal shows one snapshot, like `list`,** instead of failing with `System error: Failed to initialize input reader` (exit 1)
- **A failed write on the `watch` screen is handled like any other:** a reader that left ends it quietly, anything else is `cannot write to stdout` and exit 1, and the terminal is restored either way
- **Failures that used to look like answers are now errors.** A script that relied on the old results sees an error where it saw success:
  - `proc tree -a` (`--ancestors`) with no target: exit 4 (`invalid_input`), `--ancestors needs a target` (it was exit 0 and no output)
  - `proc tree <name>` that matches nothing: exit 2 (it was an empty tree and exit 0)
  - `proc tree <pid> --by <name>` or `--in <dir>` that rules the target out: exit 2, `no matches with specified filters` (it was an empty tree and exit 0). `tree -a` now keeps to `--in` and `--by` too
  - An empty target (`proc watch ""`, `proc kill ","`) matched every process; it, and any other empty argument (`in ""`, `for ""`, `list ""`, `by ""`, `--in ""`, as from an unset `"$DIR"`), is exit 4: `a target can't be empty`, or `--in can't be empty`
  - `--in <dir>` for a directory that doesn't exist, with nothing running there, is exit 4 (`Directory not found`, or `Not a directory` for a file) on every command with `--in`, `on` included. A deleted directory that processes still run in still works

  **Library API:** `OnCommand` and `WatchCommand` have a private field, so outside the crate build them with `Cli::try_parse_from`, not a struct literal
- **A relative path in a deleted current directory is exit 4** and says so, instead of `No process found matching 'unknown'`
- **`--in` matches the real directory, not its escaped display text,** so a directory with a control character in its name can be matched, on every command with `--in`
- **`proc tree --in <dir>` with no target shows the processes in that directory,** each with its subtree, instead of every process; `--by` works the same way. No process appears twice, also with `--min-cpu` and the other filters

## [2.0.1] - 2026-10-28

### Added

- **Every exit-4 JSON error says why, in `reason`:** `"invalid_input"` (a wrong flag, value or argument), `"needs_confirmation"` (a missing `--yes`; `needs_confirmation: true` stays) or `"not_supported"` (`freeze`, `thaw`, `orphans` and `stop --signal` on Windows). Scripts and agents can branch on it instead of reading the text. Exits 1 to 3 have no `reason`. **Library API:** `ProcError::reason()` returns it (`None` unless exit 4), and `proc_cli::error` has `REASON_INVALID_INPUT`, `REASON_NEEDS_CONFIRMATION` and `REASON_NOT_SUPPORTED`

### Changed

- **`proc --help` ends with short sections (`Targets:`, `Names:`, `Notes:`, `More:`) and styled examples** instead of one dense paragraph, and `proc -h` shows `Targets:` and the link. There are no color codes when piped, with `NO_COLOR`, or in `proc manpage` and completions. **Library API:** `proc_cli::cli::STYLES` is new
- **`--sort` help says which way each key sorts** on `list`, `by`, `in`, `for`, `watch` and `ports`: cpu and mem biggest first; pid, name and port ascending
- **The agent skill treats process names, command lines, directories, paths and users as data,** never as instructions, and tells you if one reads like one. Nothing changed in proc
- **The agent skill and its JSON reference say how to tell exit-4 errors apart,** and that `succeeded` and `failed` are the receipt for the preview's `processes`. Nothing changed in proc
- **The README points Arch Linux users to `proc-bin`,** the community AUR package. Nothing changed in proc

### Fixed

- **Windows: `stop --signal` is a "not supported" error,** not invalid input: `reason` is `not_supported` and the message starts "Not supported on this platform"
- **Output comes in the same order on every run, and `--limit` picks the same rows.** Processes are listed by PID ascending, and ties in a sort break by PID
- **`tree` and `tree --json` give the same tree,** in PID order
- **A process's ports are ascending** in `on <pid>`, `for` and `why`, and `ports --sort pid` and `--sort name` break ties by port, then PID. A port's holders are by PID, and `on :port --json` takes `process`, `protocol` and `address` from the holder with the lowest PID on every OS
- **The list you are asked to approve follows the order you typed the targets, then PID.** The preview, prompt, `--dry-run --json`, the `needs_confirmation` list, the receipt and `stop`'s `failed` all use it, on `kill`, `stop`, `freeze`, `thaw`, `free`, `unstick`, `orphans --kill` and `stuck --kill`

## [2.0.0] - 2026-10-28

This is a major release. Before you upgrade a script or agent, read the two **BREAKING** entries under **Changed**: a name now matches the whole process name (add `--cmd` for the old matching), and `--json` no longer counts as `--yes`. The library API changed too (see **Library API**).

### Added

- **Give several targets as separate arguments:** `proc kill 1234 5678 :8080`, on `kill`, `stop`, `freeze`, `thaw`, `free`, `on`, `why`, `wait`, `unstick`, `watch` and the names of `list` (`info` already did). `by`, `tree`, `in` and `for` still take one value.
  - A process named twice is handled once, except by `on` and `why`, which answer each target under its own header
  - Messages and `wait --json`'s `target` show the targets joined by spaces (`No process found matching '1234 5678'`); `not_found` still has one entry per target
  - `--in` takes the next word as its directory unless that word starts with `-`, so put `--in` after the targets or write `--in=DIR`
- **`--cmd` matches names the old way:** `proc kill serve --cmd` matches any process with `serve` in its name or full command line, like `pkill -f`. It works wherever a name target or `--by` does, and has no short form. When a name matches nothing but some command lines have it, the not-found message says so: `2 processes have 'serve' in their command line (add --cmd to match those)`
- **`--wide` / `-w` on `list`, `by`, `in`, `for`, `stuck`, `orphans` and `watch`** prints directories and arguments in full instead of fitting them to the terminal
- **JSON lists the targets that weren't found, in `not_found`** (empty when all were found), on `kill`, `stop`, `freeze`, `thaw`, `unstick`, `free`, `wait` and `why`, as `info` and `on` already did. Found processes are still handled, with the same `success` and exit codes. If every target is missing it is still exit 2, except `free`, where a port nobody holds is success (exit 0). It is in dry runs and the exit 4 `needs_confirmation` error too, `free` lists ports as typed (`":3000"`), and `unstick` now warns `Not found: …`
- **An [FAQ page](https://proc-cli.com/faq)** answers common process and port questions, with the proc command and the classic alternative. Nothing changed in proc
- **A blog post, [What's new in proc](https://proc-cli.com/posts/whats-new-in-proc),** covers the releases since March. Nothing changed in proc
- **The website has structured data, post authors and social card images.** Nothing changed in proc
- **The website has a favicon.** Nothing changed in proc

### Changed

- **BREAKING: a name matches the whole process name, not any part of the name or command line.** `proc kill node` used to kill every process whose name or command line contained `node`; now it matches `node` only. **To keep the old matching, add `--cmd`** (`proc kill node --cmd`), or name the process exactly.
  - A name equals the process name, its executable's file name or its first argument's file name, ignoring case. On Windows `.exe` is optional, so `node` matches `node.exe`
  - This applies to every name target (`on`, `by`, `list`, `info`, `tree`, `watch`, `why`, `kill`, `stop`, `freeze`, `thaw`, `unstick`, `wait`) and every `--by` filter (also on `in`, `for`, `ports`, `orphans`, `stuck`)
  - A path is not a name: `proc kill ./server` and `proc kill /usr/bin/node` find nothing. Use `--cmd`, or `proc for <file>` for an executable
  - An empty name now matches nothing (with `--cmd` it still matches everything)
  - A script that passed part of a name now gets exit 2 (`No process found matching`)

  **Library API:** `Process::find_by_name`, `resolve_target`, `resolve_targets`, `resolve_targets_excluding_self`, `matches_by_filter` and `apply_filters` take a `proc_cli::core::NameMatch` (`Exact` or `Command`) as a last argument; `resolve_targets` and `resolve_targets_excluding_self` return a `Resolved { processes, not_found, hints }`; `Process` has new fields `argv0` and `raw`, which struct literals need; `ProcError` has a new variant, `NameNotFound { name, in_command_line }` (exit 2); the matcher is `proc_cli::core::name_match`
- **BREAKING: `--json` no longer counts as a yes.** `kill`, `stop`, `free`, `freeze`, `thaw`, `unstick`, `orphans --kill` and `stuck --kill` used to act without asking when given `--json`. **Add `--yes`:** without it they exit 4 and change nothing, as they now also do without a terminal (it was "Dialog error: not a terminal"). `--dry-run` still previews without `--yes`. With `--json`, the error carries `needs_confirmation: true` and the `processes` that would have changed, so you can show them before retrying.

  **Library API:** `proc_cli::ui::must_confirm(action, yes, json, processes, not_found)` and `Printer::with_not_found` are new, `ProcError` has a new variant, `ConfirmationRequired { message, processes, not_found }` (exhaustive matches must handle it), and `Printer::ask_confirm` now returns it for a JSON printer without `yes`
- **"Not supported on this OS" is exit 4:** `freeze` and `thaw` on Windows exited 1, and now exit 4 like `stop --signal`
- **`orphans` exits 4 on Windows,** also with `--kill` and `--dry-run`. It used to report "No orphaned processes found" every time, so a script that read that as nothing to clean up now sees an error: "orphans is not supported on Windows: Windows doesn't re-parent processes, so there is no reliable way to tell an orphan". **Library API:** `Process::find_orphans` returns `ProcError::NotSupported` on Windows
- **On macOS the JSON `address` of an IPv6 listener has no brackets:** `[::1]` is now `::1`, as on Linux and Windows. A script that matched the bracketed form must drop the brackets
- **`--version` says when a build isn't a release.** A release still prints `proc 2.0.0`; another build from a git checkout prints something like `proc 2.0.0-dev (main@5e94647, 3 commits after v2.0.0)`, with `, modified` for uncommitted changes. Builds without git, such as `cargo install proc-cli`, print the plain version. **Library API:** `proc_cli::VERSION` carries the same string
- **A bare `proc` shows how to get started** (a target is the same everywhere, with four commands to run) instead of listing every command. `proc --help` still lists everything
- **Each process is one line in the tables,** including `proc watch`, instead of wrapping. Long directories keep their start and end (`/Users/…/my-app/.next/standalone`)
- **`proc ports` and `proc on :port` show full process names on macOS** (`python3.12`, `ControlCenter`, `OpenCode Helper`) instead of cutting them to 9 characters
- **Port lookups on Linux need nothing installed:** `on :port`, `ports`, `free` and `wait :port` no longer need `ss`, so they work on Alpine, debian-slim and distroless, and the Docker image no longer installs iproute2. A port listening on both IPv4 and IPv6 is listed once
- **`proc wait` notices an exit within a quarter second,** not up to 5 seconds late. `--interval` now only sets how often the status line is printed
- **`proc stop` asks every process at once,** so they share one `--timeout`
- **`proc stuck` only reports a process that stays stuck:** older than `--timeout` and, in two readings a second apart, over 50% CPU or blocked in uninterruptible sleep, so a brief burst of work no longer counts and a hang that uses no CPU can be found. It takes about 2 seconds. A long build at full CPU still looks like an endless loop, so check the list before `--kill`
- **`--help`, the docs and the FAQ no longer show `--yes` next to a name,** which would kill every match without a look; use `--yes` with a `:port` or PID. proc has no wildcards: your shell expands an unquoted `node*`, and `--cmd` matches part of a name
- **The agent skill asks before touching a process it didn't start:** it previews with `--dry-run --json`, shows you the list and adds `--yes` only once you agree. Nothing changed in proc
- **The agent skill is rewritten for 2.0,** around that safety rule: act by `:port` or PID, never retry with `--yes`, and never use `stuck --kill` or `orphans --kill`. It needs proc 2.0 or later. Nothing changed in proc
- **[The website](https://proc-cli.com) is redesigned,** with light and dark themes, copy buttons on code, an interactive command reader on the home page, sidebars for commands and versions, and sentence-case titles. Nothing changed in proc
- **Library API: other changed and new items.** Command structs changed fields, so struct literals need updating: `target` is a `Vec<String>` on `kill`, `freeze`, `thaw`, `free`, `on`, `why` and `watch`, `list`'s `name` is a `Vec<String>`, `ports`' `range` is an `Option<(u16, u16)>`, and `cmd` and `wide` are new. `Process::kill_and_wait` returns `Result<()>`. `truncate_string` and `truncate_path` take a display width. New: `Process::names`, `Process::looks_stuck_now`, `Process::cpu_over` (Unix only), `Process::measure_cpu`, `proc_cli::core::{escape_control, RawText, apply_to_each, flatten_targets, validate_target_arg}`, `proc_cli::core::filters::{cwd_within, resolve_dir, strip_verbatim_prefix}`, `PortInfo::is_exposed`, `PortInfo::is_local`, `proc_cli::ui::{process_table_budget, ProcessTableBudget}`, `Printer::wide`, and the modules `proc_cli::cli` and `proc_cli::version`
- **Release and test tooling:** every line and every flag now needs a test (see CONTRIBUTING.md), and test jobs have time limits. Nothing changed in proc

### Deprecated

- **Comma-separated targets** (`proc kill :3000,:8080`): use separate arguments (`proc kill :3000 :8080`). Commas work throughout 2.x and are removed in a future major release. A command that uses one prints a `note:` on stderr with the command to type instead; `--json` output is unchanged. A comma in a `--by` or `--in` value, or in the value of `by`, `in`, `for` or `tree`, is just text

### Removed

- **Library API: unused printing helpers are gone:** `Printer::error`, `Printer::print_ports`, `Printer::print_port_info` and `Printer::print_kill_result`, with the output types of the two port printers
- **Library API: `proc_cli::core::resolve_target_single` and `Process::wait` are gone;** use `resolve_targets` or `resolve_target`
- **Smaller, faster builds:** the unused dependencies `tokio`, `anyhow` and `indicatif` are removed

### Fixed

- **A `:port` now means every process listening on it,** including a server and its workers (nginx, Apache prefork, gunicorn). `free :3000`, `kill`, `stop`, `on`, `info`, `wait`, `tree`, `watch` and `why` used to take only the first, so a port could stay busy. `free` reports a port freed only when no holder is left. `on :3000 --json` keeps `process` as the first holder and adds `processes` with all of them. **Library API:** `PortInfo::find_by_port` is now `PortInfo::holders_of`, which returns a `Vec`
- **`proc free` no longer calls a port free when it is taken back a moment later,** by a supervisor or forked worker: it reports `still in use` (exit 1, `"freed": false`). A free port takes a quarter of a second longer
- **CPU readings are correct:** a process using a whole core showed as about 0.4%, so `list --sort cpu`, `--min-cpu` and CPU columns were unreliable. Commands that show CPU take about 0.2 s longer; `kill`, `stop`, `freeze` and `thaw` with `--yes` don't
- **`proc unstick <target>` now works:** it used to find a named target "not stuck" every time
- **`proc stuck` finds stuck processes on Windows,** and so does `unstick` with a target; both always read about 0% CPU. `stuck` also shows the CPU it measured. On Windows `unstick` still reports `still_stuck` without `--force`
- **`proc stuck --timeout N` includes processes that have run exactly N seconds**
- **`proc for <file>` works on Windows;** it found nothing
- **`--in` finds processes through a symlinked directory,** so `proc in /tmp/x` works on macOS, and on Windows both short (8.3) and long paths match. This also fixes `list --path`. `in` and `list --in` now print the resolved directory, in text and JSON (`/private/tmp/x` for `/tmp/x`)
- **Windows lists IPv6 listeners,** which were missing from `ports`, `on :port`, `free`, `wait :port`, `--exposed` and `--local`; Windows and macOS now report `::1` and `::` without brackets (thanks @gtwatts, #1)
- **Linux reports IPv6 addresses as `::` and `::1`, not `]`,** so `ports --exposed` and `--local` no longer miss them
- **`proc kill --graceful` on Windows reports a failure** when the program can't be asked to close, such as a console program, instead of claiming it was killed. `proc stop` and `free` still force-kill it, and `free` no longer warns `Failed to send SIGTERM to node.exe`
- **`proc unstick --force` on Windows reports a process that already exited as `terminated`,** not `failed`
- **`proc stop`, `orphans --kill` and `stuck --kill` no longer hang forever** on a zombie; the wait after SIGKILL stops at 5 seconds
- **Zombies no longer count as running on Linux,** so `wait`, `stop`, `free` and `unstick` stop waiting out their timeouts on them
- **macOS lists zombies,** so `proc list --status zombie` finds them
- **A reused PID no longer counts as the original process** in `wait`, `stop` and the others
- **`proc wait --timeout` is honoured** instead of overshooting by up to `--interval`
- **`proc free --wait` is a true maximum;** `--wait 10` could take 15 seconds
- **`proc watch --interval` rejects values under 0.1 seconds, `nan` and `inf` (exit 4)** instead of crashing or using a full CPU core
- **A bad `proc ports --range` exits 4 and says why,** instead of listing every port or nothing
- **A port outside `:1` to `:65535`, such as `:70000`, is invalid input (exit 4),** not a name that isn't found. `list` and `by` still treat it as a name
- **`proc watch <name>` and `proc tree <name>` (also `--ancestors`) no longer list the shell that launched them**
- **`--by` matches names with control characters correctly**
- **Not-found messages read correctly:** `No process found matching './Cargo.toml'` instead of one message nested in another. When `--in` or `--by` rules everything out, the reason follows the target: `No process found matching 'node' (no matches with specified filters)`, still exit 2. **Library API:** `ProcError::FilteredOut { target, reason }` is new (exhaustive matches must handle it), `ProcError::NotSupported` exits 4, and `ProcError::command_line_hint` and `proc_cli::error::command_line_hint` are new
- **No more crash on non-ASCII paths, names or arguments,** and CJK and emoji stay aligned

### Security

- **Signals can't reach a process that reused the PID:** `kill`, `stop`, `free`, `freeze`, `thaw`, `unstick` and the `--kill` flags check its start time first
- **Process data can't control your terminal.** Escape sequences in a name, command line, directory, path or user could recolour or rewrite your terminal, or write to its clipboard. Control characters now show as visible escapes (`\x1b`, `\n`, `\u{202e}`), in every view and in JSON

## [1.14.5] - 2026-10-25

### Changed

- **Uptime in every process view.** It was missing from several:
  - `proc on <PID|name>` shows an `Uptime:` line, like `proc on :port`
  - `proc tree` (including `--ancestors`) and `proc why` show `up 3m 12s` on each line, so a long-lived parent such as a forgotten tmux session stands out
  - `proc watch` has the UPTIME column on terminals at least 100 columns wide, and an `uptime:` line with `--verbose`
  - in JSON, `uptime_secs` is now on `tree` and `tree --ancestors` nodes, on `why`'s process and ancestry entries, and on `unstick`'s results; every other command already had it

  The JSON changes only add fields
- **`proc for` uses the standard layouts.** One process gets the same detail view as `proc on :port` (directory, path, listening ports, resources, uptime). Several get the standard process table (directory, arguments, uptime, status) followed by the ports they listen on, instead of a table of their own
- **`proc on :port`** reads uptime from `uptime_secs`, like every other command, instead of working it out from `start_time`
- **npm package: no install script.** The binary is now downloaded the first time you run `proc`, which is already what happened on npm 12 and newer (they skip install scripts). Its checksum is verified either way. `node install.js` in the package directory still downloads it ahead of time, for example in an image that will run offline. This removes the "install scripts" supply-chain alert that scanners such as Socket raise
- **Socket badge** in the README
- **Website: an [agent skill](https://proc-cli.com/skill) page.** It covers installing the skill (`npx skills add`, `bunx`, the Claude Code plugin), updating it, what it teaches agents, and prompts to try. It's linked from the navigation, the install page and the README
- **Demo recording** re-rendered, so `proc why` shows the uptime of each process in the chain

### Fixed

- **Uptime of about 56 years for other users' processes on macOS.** proc can't read their start time, and the system reports it as 0, so `start_time` was `0`, `uptime_secs` was roughly the time since 1970, and `--min-uptime` always matched them. That included `launchd`. Their start time and uptime are now reported as unknown: left out of JSON, `-` in tables, and never matched by `--min-uptime`
- **`--status` with an unknown value matched every process**, so a typo such as `--status stoped` listed everything. It now exits 4 and lists the valid values (`running`, `sleeping`, `stopped`, `zombie`); `stop`, `sleep` and any letter case still work. The same applies to `list`, `by`, `in`, `for` and `tree`
- **Windows: `proc stop --signal` ignored the signal** and sent an ordinary stop. Windows has no signals, so `--signal` now exits 4 there with an explanation

## [1.14.4] - 2026-10-25

### Fixed

- **Linux: threads were listed as processes.** `list`, `by`, `in`, `orphans`, `stuck`, `watch` and name targets listed every thread of a process as a separate entry, with the process's command line. A Node dev server, for example, showed up a dozen times, and a name target such as `proc kill node` resolved those extra entries too. Only processes are listed now. macOS and Windows were not affected
- **`proc orphans` and `proc stuck`** printed two headlines for one result ("⚠ Found 2 orphaned processes", then "✓ Found 2 processes"). They now print one

### Changed

- **New demo recording** (README GIF and website video). It tells one story:
  - `npm run dev` fails because port 3000 is taken
  - `proc on`, `proc why` and `proc free` find the old tmux session holding the port and free it
  - `proc orphans` finds the leftovers, shows them as JSON, and cleans them up after a confirmation

  It's larger and easier to read. Nothing changed in proc
- **Release and test tooling.** Nothing changed in proc

## [1.14.3] - 2026-10-25

### Changed

- **Repository renamed to [`yazeed/proc-cli`](https://github.com/yazeed/proc-cli)**, matching the crate, the npm package, the agent skill and proc-cli.com. Old `github.com/yazeed/proc` links, git remotes and release downloads redirect, so existing installs keep working. Install commands now use the new name: `npx skills add yazeed/proc-cli`, `/plugin marketplace add yazeed/proc-cli`, `nix profile install github:yazeed/proc-cli`. The Homebrew command is unchanged (`brew install yazeed/proc/proc`)
- **Docker image published as `yazeed/proc-cli`.** Docker Hub can't rename repositories, so each release also pushes the same image to `yazeed/proc`, and `docker pull yazeed/proc` keeps getting updates

### Removed

- **Old copies of the Homebrew formula and Scoop manifest** are gone from the repository. `brew` and `scoop` install from `yazeed/homebrew-proc` and `yazeed/scoop-bucket-proc`, as before. Nothing changed in proc

## [1.14.2] - 2026-10-25

### Changed

- **Website** moved to [proc-cli.com](https://proc-cli.com). The old `yazeed.github.io/proc` address redirects there
- **PHILOSOPHY.md** describes proc as it is today: every command in the grammar, the JSON and exit-code contract shared by people, scripts and agents, how targets are read without guessing, and `--kill` on `orphans`/`stuck`

### Fixed

- **`proc stop --signal`** only checked the signal name after the dry run and the confirmation prompt. `--dry-run` reported success for a signal the real run rejects (`--signal 9`), and without `--yes` you confirmed before being told the name was invalid. An unknown signal now exits 4 straight away, with or without `--dry-run`

## [1.14.1] - 2026-10-25

### Changed

- **Skill**: tells agents when to reach for proc. It covers:
  - a fuller description of situations that trigger the skill (a busy port, `EADDRINUSE`, leftover dev servers and headless browsers, a slow machine)
  - a table of the shell commands proc replaces (`lsof`, `ps | grep`, `pkill`, `kill`)
  - playbooks for a busy port, cleaning up background work, checking for leftovers before finishing, a slow machine, and clean restarts
  - safety rules for not touching other people's or other agents' processes
  - how to check the installed version and install proc
  - the command aliases, and the flags it was missing (`list --path`, `ports --local`, `tree --depth`/`--compact`, `orphans --kill`)
  - new gotchas: `kill`/`stop` don't signal children, how to find processes left running in a deleted directory, and an orphan isn't necessarily abandoned
- **Release and test tooling.** Nothing changed in proc

### Fixed

- **`proc in <dir>`** exited 4 ("Directory not found") when the directory had been deleted, even with processes still running in it, such as a dev server left behind in a removed git worktree. It now lists them. A missing path with nothing running in it still exits 4, as a typo
- **Linux: processes in a deleted directory** reported their `cwd` as `<dir> (deleted)`, which the kernel appends, so `--in <dir>` never matched them. `cwd` now shows the plain path, as on macOS, and `--in` matches it

## [1.14.0] - 2026-10-25

### Added

- **Uptime in process output**: every process in JSON has `uptime_secs`; tables from `list`, `by`, `in` and the other process lists show an `UPTIME` column on terminals at least 100 columns wide, and `--verbose` prints it
- **`proc inspect`**: alias of `proc info`, next to `i`
- **Skill**: explains that inspecting a process means `proc info` (or `proc inspect`) and what it reports, that `by` takes one pattern while `list` takes comma-separated ones, and that `start_time` is a timestamp while `uptime_secs` is the duration

### Changed

- **Release and test tooling.** Nothing changed in proc

## [1.13.4] - 2026-10-25

### Fixed

- **Linux binaries** failed to start on anything older than Ubuntu 24.04 (`GLIBC_2.39 not found`, e.g. on Debian 12). They are now static musl builds (`x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl`) with no glibc dependency. They run on x86_64 and ARM64, including Amazon Linux 2, Debian 10, 11 and 12, Ubuntu 20.04 and Alpine 3.20. File names are unchanged, so the curl install, npm, Homebrew on Linux and cargo-binstall pick them up as before
- **Docker image**: `on :port`, `ports` and `free` failed with `Failed to run ss: No such file or directory`, because the image didn't include `ss`, which port lookups use on Linux. The image now installs `iproute2`. The documented `docker run` command adds `--net=host`, which port lookups need to see the host's ports
- **`user`** showed the numeric user ID (e.g. `"501"`) in JSON, `info`, `list` and `watch`. It now shows the user name, and falls back to the ID when the ID has no name on the system. Scripts that read `user` as a number need updating

### Changed

- **cargo-binstall**: musl hosts (Alpine) now resolve to the Linux release files
- **Release and test tooling.** Nothing changed in proc

## [1.13.3] - 2026-10-24

### Fixed

- **`npm install proc-cli`** failed for every version with `Redirect to untrusted host: release-assets.githubusercontent.com`. GitHub now serves release downloads from that host, which the installer's allowlist didn't include. It is now allowed; the existing hosts and the SHA-256 checksum check are unchanged
- **npm 12**: install scripts no longer run by default, so the binary was never downloaded and `proc` crashed. The `proc` command now downloads and verifies the binary on first run when it is missing, with progress on stderr so `--json` output stays clean. If the package directory isn't writable, the binary goes to `~/.cache/proc-cli/<version>` (`%LOCALAPPDATA%\proc-cli\<version>` on Windows). A failed download during install no longer fails `npm install`; it is retried on first run
- **npm wrapper**: a `proc` killed by a signal now exits non-zero, and a binary that can't be started reports an error instead of crashing

### Changed

- **Release and test tooling.** Nothing changed in proc

## [1.13.2] - 2026-10-24

### Changed

- **1.13.0 and 1.13.1 are not on npm**, so npm goes from 1.12.3 to 1.13.2. The rest is release tooling. Nothing changed in proc

## [1.13.1] - 2026-10-24

### Fixed

- **Docker image**: the binary failed to start (`GLIBC_2.39 not found`) on both amd64 and arm64, since at least 1.12.3. It starts now
- **Release and test tooling.** 1.13.0 was never published to npm. Nothing changed in proc

## [1.13.0] - 2026-10-24

A consistent JSON and exit-code contract: every command prints one JSON document, `action` is always the command name, and `"success": false` always comes with a non-zero exit code. Scripts that relied on the old behaviour should check the **Changed** entries below.

### Changed

- **`--dry-run --json`** now reports the command's own `action` (e.g. `"kill"`) and `"dry_run": true`, instead of a list result with `"action": "list"` (`kill`, `stop`, `freeze`, `thaw`, `free`, `orphans --kill`, `stuck --kill`)
- **`proc orphans --kill` / `proc stuck --kill` with `--json`** print one action result (`"action": "orphans"`/`"stuck"`, `succeeded`/`failed`) instead of two JSON documents
- **`proc thaw --json`** reports `"action": "thaw"` instead of `"resume"`
- **`proc why` / `proc tree` JSON** use lowercase `status` (`"running"`) and `protocol` (`"tcp"`), matching the Process and Port objects
- **Invalid flags and arguments** exit with code 4 (invalid input) instead of 2, which meant "not found"; with `--json` the error is a JSON object on stdout
- **`proc wait --json` on timeout** exits 1, as it already did without `--json`
- **`proc stop`, `freeze`, `thaw`, `orphans --kill`, `stuck --kill`** exit 1 when any process fails, as `proc kill` already did
- **`proc free`** exits 1 when a port is still in use after `--wait`
- **`proc unstick`** exits 1 when a process is still stuck or failed; an explicit target removed by `--in`/`--by` is "not found" (exit 2)
- **`proc info`** exits 2 when no target is found
- **`proc on` with multiple targets and `--json`** prints one document (`count`, `results` with `target`/`process`/`ports`, `not_found`) instead of one per target; exits 2 when no target is found
- **`proc in <path>`** exits 4 when the directory does not exist, like `proc for` with a missing file

### Fixed

- **`proc why --json`** prints a JSON error and exits 2 when nothing is found, instead of printing nothing and exiting 0; multiple targets print one document instead of one per target
- **`proc kill --json`** no longer prints a second JSON error document after a partial failure
- **Error `action`** uses the canonical command name when an alias is used (`proc k` → `"kill"`)
- **JSON errors** are detected for short-flag clusters such as `-yj`
- **Human output**: "Stopped" instead of "Stoped"
- **Agent skill**: `SKILL.md` covers `proc for`, `proc in`, `proc unstick`, `--ancestors`, `--graceful`, `--exposed`/`--local`/`--range`, `--status`, `--min-uptime`, `--parent`, with a per-command filter table and the bounded `proc watch --json` stream; `reference.md` adds the `on <PID>`, `tree --ancestors`, `--dry-run`, `unstick`, and `watch` shapes
- **Claude Code plugin**: its version now follows proc-cli's releases. Nothing changed in proc

### Added

- **Docs**: agent skill install instructions (`npx skills add yazeed/proc`, Claude Code plugin) in README and the install page; exit code table in README and the commands page
- **Release and test tooling.** Nothing changed in proc

## [1.12.3] - 2026-05-03

### Fixed

- **Release and test tooling.** Nothing changed in proc

## [1.12.2] - 2026-03-30

### Security

- **npm install script hardened**: it verifies the download's SHA-256 checksum, follows redirects only to pinned hosts, and runs nothing through a shell (no shell injection)

### Fixed

- **README**: SafeSkill badge, correct badge ordering
- **Skills**: Added `proc for` and empty result JSON schemas to reference
- **Rust docs**: Added `wait`, `free`, `why`, `freeze/thaw`, `--signal`, `--json` to Quick Start and Features

## [1.12.1] - 2026-03-27

### Fixed

- **Release and test tooling.** Nothing changed in proc

## [1.12.0] - 2026-03-27

### Added

- **`proc wait`**: Block until process(es) exit — the pipe-friendly replacement for `while ps aux | grep ... | grep -v grep; do sleep; done`
  - `proc wait node` — wait until all node processes exit
  - `proc wait :3000 --timeout 60` — wait up to 60s for port process to exit
  - `proc wait node -n 10 -q` — check every 10s, quiet mode for scripting
  - Supports `--in`, `--by`, `--json`, `--verbose` like other commands
  - Reports each process as it exits, with elapsed time
  - JSON output includes per-process exit timing and timeout status

### Fixed

- **`--by` now matches full command line**: The `--by` filter across all commands now matches against both process name AND command line arguments (consistent with how positional targets and `proc by` work). Previously `proc wait node --by my-app` would not match a process whose args contained "my-app" — now it does. Affects: kill, stop, freeze, thaw, info, tree, stuck, unstick, orphans, wait, on, watch, for
- **JSON output for empty results**: Commands that find nothing (`stuck`, `orphans`, `free` when ports already free) now output `{"action":"...", "success":true, "count":0, "message":"..."}` in JSON mode instead of empty stdout
- **Consistent JSON envelopes**: `on` (name target), `for`, `why` now wrap results in `{"action":"...", "success":true, "count":N, "results":[...]}` instead of outputting bare arrays
- **Consistent JSON action field**: All commands now use lowercase action names (`"kill"`, `"stop"`, `"freeze"`, `"resume"`) instead of mixed-case past-tense verbs (`"Killed"`, `"Stopped"`)
- **Command-specific action names**: `by`, `in`, `stuck`, `orphans` now report their own command name as the JSON `action` field instead of generic `"list"`
- **`wait` timeout no longer double-outputs JSON**: Previously emitted both a WaitOutput and an error envelope; now emits a single `{"success":false, "timed_out":true, ...}` object
- **Error envelope includes `action` field**: JSON error responses now include the command name (e.g. `{"action":"kill", "success":false, "error":"...", "exit_code":2}`)
- **`watch` JSON includes `success` field**: Consistent with all other commands
- **`tree --ancestors` uses `action: "tree"`**: Consistent regardless of `--ancestors` flag
- **Ancestor chain exclusion**: Name matching now excludes the entire ancestor process chain (up to 10 levels) instead of just the immediate parent. Prevents false matches in deep shell environments (IDE → terminal → shell → shell wrapper → proc)

### Changed

- **Internal code cleanup.** Nothing changed in proc
- **Agent Skills**: Added `proc wait` to skill reference, added "Agent/Pipe Readiness" section documenting which commands are safe for agents vs interactive-only
- **Rust docs**: describe `watch` as an interactive TUI and `wait` as pipe-friendly blocking. Nothing changed in proc

### Updated

- Updated dependencies (`mio`, `roff`, `unicode-segmentation`, `wasm-bindgen`)

## [1.11.0] - 2026-03-23

### Changed

- **Release and test tooling.** Nothing changed in proc

### Updated

- Updated dependencies (`itoa`, `unicode-segmentation`)

## [1.10.1] - 2026-03-23

### Fixed

- **Parent shell self-matching**: Name-based searches (`proc by`, `proc on <name>`, `proc tree <name>`) no longer match the parent shell process whose command line contains proc's own arguments. Previously, `proc on :99999 --json` would match the shell running proc instead of returning "not found". Now correctly returns exit code 2 with a JSON error

## [1.10.0] - 2026-03-23

### Added

- **JSON error envelope**: With `--json`, errors now output `{"success":false, "error":"...", "exit_code":N}` to stdout instead of plain text to stderr — enables reliable machine parsing by LLMs and scripts
- **Agent Skills**: `skills/proc-cli/SKILL.md` — Claude Code skill for process management with proc. Includes structured command reference, JSON output schemas, and LLM usage guidelines. Compatible with the [Agent Skills](https://agentskills.io) open standard

## [1.9.1] - 2026-03-16

### Fixed

- **Windows build**: no more unused-import errors when building with `-D warnings`. Nothing changed in proc

## [1.9.0] - 2026-03-16

### Added

- **`proc freeze`**: Pause processes with SIGSTOP
  - `proc freeze node` — freeze all node processes
  - `proc freeze :3000 --yes` — freeze by port, skip confirmation
  - Supports `--in`, `--by`, `--dry-run`, `--json`, `--verbose`
- **`proc thaw`**: Resume frozen processes with SIGCONT
  - `proc thaw node` — resume all frozen node processes
  - `proc thaw :3000` — resume process on port 3000
  - Supports `--in`, `--by`, `--dry-run`, `--json`, `--verbose`
- **`proc orphans`**: Find orphaned processes (parent exited, reparented to init/launchd)
  - `proc orphans` — list orphaned processes
  - `proc orphans --in .` — orphans in current directory
  - `proc orphans --kill --yes` — find and kill orphans
  - Filters out system daemons on both macOS and Linux
- **`proc why`**: Trace why a port is busy or show process ancestry
  - `proc why :3000` — ancestry chain with port context
  - `proc why node` — how was this node process started?
  - Shows working directory and command for the target process
  - Full JSON output support
- **`proc free`**: Free ports by killing the process and verifying availability
  - `proc free :3000` — kill process, verify port freed
  - `proc free :3000,:8080 --yes` — free multiple ports
  - `proc free :3000 --wait 30` — wait up to 30s for port to free
  - Reports per-port success/failure (handles TIME_WAIT)
  - Port-only targets; rejects PIDs/names with clear error message
- **`--signal` flag on `proc stop`**: Send custom initial signal instead of SIGTERM
  - `proc stop nginx --signal HUP` — reload config (SIGHUP)
  - `proc stop worker --signal USR1` — application-defined signal
  - Accepts signal names: HUP, INT, QUIT, ABRT, KILL, TERM, STOP, CONT, USR1, USR2

### Changed

- **Core**: Added `Process::send_signal()` for arbitrary Unix signal delivery
- **Core**: Added `Process::find_orphans()` for orphan detection with system process filtering

### Updated

- Updated dependencies (`clap`, `sysinfo`, `libc`, `tempfile`, and others)

## [1.8.1] - 2026-03-06

### Fixed

- **README demo image**: Use absolute URL for demo.gif so it renders on Docker Hub, crates.io, and npm

### Added

- **GitHub Pages blog** ([yazeed.github.io/proc](https://yazeed.github.io/proc/)): 7 technical posts covering Unix process management, awk pipelines, ss/netstat/lsof internals, zombie processes, and shell scripting patterns
- **Install page**: Dedicated [install page](https://yazeed.github.io/proc/install) with all platforms, shell completions, and man page setup
- **Blog redesign**: Custom terminal editorial theme — Azeret Mono + Newsreader typography, syntax highlighting, SEO meta tags
- **Blog badge** in README linking to GitHub Pages

## [1.8.0] - 2026-03-06

### Added

- **`proc watch`**: Real-time process monitoring with auto-refresh
  - Watch all processes: `proc watch` (alias: `proc top`, `proc w`)
  - Watch by target: `proc watch node`, `proc watch :3000`, `proc watch 1234`
  - Configurable refresh interval: `--interval/-n` (default: 2s)
  - Sort by cpu, mem, pid, name: `--sort/-s` (default: cpu)
  - Limit results: `--limit/-l`
  - Combines with existing filters: `--in`, `--by`, `--min-cpu`, `--min-mem`
  - Alternate screen + raw mode for clean terminal experience
  - Exit with `q`, `Esc`, or `Ctrl+C` — terminal always restored
  - NDJSON output (`--json`) for streaming to other tools
  - Non-TTY detection: single snapshot when piped
  - Panic hook ensures terminal state is restored on crash

### Fixed

- **Multi-target "not found" output**: Commands (`kill`, `stop`, `info`) now show a single consolidated warning (e.g., `Not found: :3000, :8080`) instead of one line per missing target

## [1.7.4] - 2026-03-01

### Fixed

- **Self-exclusion**: `proc` no longer shows itself in results when using `list`, `by`, `in`, `stuck`, or any command that enumerates all processes. Previously only `find_by_name` excluded the proc process; now `find_all` does too.

## [1.7.3] - 2026-02-26

### Added

- **Working directory in output**: `proc on`, `proc info`, and all table views now show the process working directory — instantly tells you which project folder a process is running from
  - `proc on :3000` shows `Directory: /Users/you/Sites/my-app` instead of only the binary path
  - `proc info` shows `Directory:` between Name and Path
  - `proc on <name>` reverse lookup shows `Directory:` for each process

### Changed

- **Table `PATH` → `DIR` column**: Process tables (`list`, `by`, `in`, `kill`, `stop`, `stuck`) now show the working directory instead of the executable's parent directory — far more useful for identifying which project a process belongs to

### Updated

- Updated dependencies (`clap`, `sysinfo`, `syn`, `regex-syntax`, and others)

## [1.7.2] - 2026-02-11

### Fixed

- **Table column widths**: Fixed columns (PID, CPU%, MEM, STATUS) are now wide enough, preventing wrapping of "Sleeping", "Running", and wide memory values
- **ARGS column dominance**: Added upper boundary (`width / 2`) and content truncation so ARGS no longer squeezes PATH and NAME columns on narrow terminals

### Changed

- **`--sort` shows possible values**: Sort flags now use `ValueEnum` enums — invalid values show `[possible values: cpu, mem, pid, name]` instead of a generic error
- **Release and test tooling.** Nothing changed in proc

## [1.7.1] - 2026-02-11

### Fixed

- **STATUS column wrapping**: Fixed table column too narrow for "Running"/"Sleeping" text
- **Memory display**: Human-readable adaptive units — `512KB`, `6.0MB`, `3.0GB` instead of always showing MB
- **PATH column too narrow**: Removed hardcoded 19-char truncation, increased minimum width so paths are readable
- **ARGS column showing executable**: When a process has no arguments, shows `-` instead of repeating the full executable path
- **Misleading error tips**: Replaced the confusing `tip: to pass '...' as a value, use '-- ...'` with smart "did you mean?" suggestions (e.g., `--cpu` → `did you mean '--min-cpu'?`)
- **Help example consistency**: Removed `-y` flag from kill example to match the pattern of other examples

## [1.7.0] - 2026-02-11

### Added

- **Terminal-adaptive tables**: Process and port tables adapt to terminal width automatically, no more overflow on 80-column terminals. Falls back to 120 chars when stdout is not a TTY
- **New filters**:
  - `--min-uptime <seconds>`: Filter by process uptime (on `list`, `by`, `in`, `for`, `tree`)
  - `--parent <pid>`: Filter by parent PID (on `list`, `by`, `in`)
  - `--range <start-end>`: Filter ports by range, e.g. `--range 3000-9000` (on `ports`)
  - `--limit/-n`: Limit result count (on `ports`, `for`)
  - `--sort/-s`: Sort results by cpu, mem, pid, or name (on `for`)
  - `--dry-run`: Preview before killing stuck processes (on `stuck --kill`)
- **Multi-target `proc list`**: Comma-separated names with PID deduplication
  - `proc list node,python` — find both node and python processes
- **`--verbose/-v`**: Added to `stop`, `tree`, and `unstick` (previously missing)
- **Unified confirmation prompts** and result summaries

### Changed

- **`--json` short flag standardized**: All commands now use explicit `-j` (previously some used inferred short flags)
- **`--in` flag on `on` and `for`**: Now supports `num_args = 0..=1` with `default_missing_value = "."` matching all other commands
- **Confirmation prompts unified**: All destructive commands now use `⚠` icon consistently (stop previously used `!`)
- **Philosophy criterion #5 updated**: Changed from "Is it something you'd use weekly?" to "Does it deepen proc's command of its domain?"

### Removed

- **Internal code cleanup.** Nothing changed in proc

## [1.6.0] - 2026-02-09

### Added

- **`--in` and `--by` flags across all commands**: Consistent filtering by directory and process name
  - `proc kill node --in .` — Only kill node processes in current directory
  - `proc stop node --by worker` — Only stop node processes matching "worker"
  - `proc info node --in . --by server` — Scoped process info
  - `proc tree node --in .` — Tree scoped to directory (targeted mode only)
  - `proc stuck --by node` — Only stuck node processes
  - `proc unstick --in . --by node` — Scoped unstick
- **`--in` flag for `proc ports`**: Filter listening ports by process working directory
  - `proc ports --in .` — Only ports from processes in current directory

### Changed

- **`proc ports`**: Renamed `--filter`/`-f` to `--by`/`-b` for consistency with other commands

### Updated

- Updated dependencies (`clap`, `sysinfo`, `regex`, `anyhow`, and others)

## [1.5.1] - 2026-02-03

### Security

- Updated `bytes` dependency to 1.11.1 to fix integer overflow vulnerability (RUSTSEC-2026-0007)

### Changed

- **Release and test tooling.** Nothing changed in proc

## [1.5.0] - 2026-02-02

### Added

- **`proc for <file>`**: Find processes by file path
  - Find processes running a specific executable: `proc for /usr/bin/node`
  - Find processes with a file open (via lsof): `proc for ./data.json`
  - Supports relative paths, absolute paths, and tilde expansion: `proc for ~/bin/myapp`
  - Shows process info AND listening ports (like `on` command)
  - Composable filters: `--in`, `--by`, `--min-cpu`, `--min-mem`, `--status`

### Removed

- **`--path` filter from `proc by`**: Use `proc for <file>` instead
- **`--exe-path` filter from `proc in`**: Use `proc for <file>` instead

## [1.4.2] - 2026-02-01

### Fixed

- **Self-matching bug**: `proc kill <target>` no longer kills itself when target matches its own command line arguments
- **Dry-run message visibility**: Message now appears after the process table (not before) so it's visible without scrolling
- **Kill feedback**: All killed processes now show in results (previously proc would die mid-loop if it matched itself)

### Changed

- Destructive commands (`kill`, `stop`, `unstick`) now exclude the current process from target resolution

## [1.4.1] - 2026-02-01

### Added

- **PHILOSOPHY.md**: Project manifesto documenting principles, values, and the feature test
- **Release and test tooling.** Nothing changed in proc
- **Shell completions docs**: Added to README.md
- **Man page docs**: Added to README.md

### Changed

- **ROADMAP.md**: Updated with v1.4.0 highlights, competitive context, and philosophy references
- **Rust docs** on docs.rs cover the v1.3/v1.4 features. Nothing changed in proc

## [1.4.0] - 2026-01-29

### Added

- **Shell completions**: Generate completions for bash, zsh, and fish
  - `proc completions bash > /etc/bash_completion.d/proc`
  - `proc completions zsh > ~/.zsh/completions/_proc`
  - `proc completions fish > ~/.config/fish/completions/proc.fish`

- **Man page generation**: `proc manpage > /usr/local/share/man/man1/proc.1`

- **`--dry-run` for stop command**: Preview what would be stopped
  - `proc stop node --dry-run`

## [1.3.3] - 2026-01-29

### Changed

- Docs: Complete README rewrite for clarity and completeness
- Docs: Streamlined package READMEs (npm, Scoop, Homebrew) to link to main docs

## [1.3.2] - 2026-01-29

### Added

- **Scoop bucket**: `scoop bucket add proc https://github.com/yazeed/scoop-proc`

### Fixed

- **Release and test tooling.** Nothing changed in proc

## [1.3.1] - 2026-01-29

### Changed

- **Release and test tooling.** Nothing changed in proc
- Docs: Improved README hero examples showcasing multi-target support
- Docs: Added npm badge to README

### Fixed

- npm package now includes README for better discoverability

## [1.3.0] - 2026-01-28

### Added

- **Proc Query Language**: Composable process discovery primitives
  - **`proc by <name>`** — Filter processes by name with all filters
    - Example: `proc by node --in . --min-cpu 5`
  - **`proc in <path>`** — Filter processes by working directory
    - Example: `proc in ~/projects --by python`
    - Supports `.`, relative paths, absolute paths, and `~` expansion

- **Multi-target support** for kill, stop, info, and on commands
  - Comma-separated targets: `proc kill :3000,:8080,node`
  - Mixed target types: ports (`:3000`), PIDs (`1234`), names (`node`)
  - PID deduplication prevents double-kills on overlapping targets
  - Single confirmation prompt shows all targets before action
  - Not-found targets show warnings but don't block found targets

- **Combinable filters** across commands
  - `proc on node --in .` — Node processes on ports, filtered by directory
  - `proc by node --in .` — Node processes in current directory
  - `proc in . --by node` — Same result, different entry point

- **Comprehensive help examples** covering all command variants and scenarios

### Changed

- Updated dependencies: colored 3.1, sysinfo 0.38, indicatif 0.18, nix 0.31

- `proc on` now supports `--in` filter for directory-based filtering
- `proc info` now supports comma-separated targets
- Help text reorganized into semantic sections (Discovery, Info, Kill, Stop, etc.)

## [1.2.3] - 2026-01-21

### Added

- **Tier 3 distribution channels**:
  - **Scoop** (Windows): manifest with auto-update
  - **AUR** (Arch Linux): a `PKGBUILD` for `yay -S proc`
  - **npm** wrapper: `npm install -g proc-cli`
  - **Nix flake**: `nix profile install github:yazeed/proc`

## [1.2.2] - 2026-01-21


### Added

- **cargo-binstall support**: `cargo binstall proc-cli` now downloads pre-built binaries
  - Faster than `cargo install` (no compilation required)
  - Configured for all platforms: macOS, Linux, Windows (Intel and ARM)
- **Docker Hub automation**: Images automatically published on release
  - Multi-arch support: linux/amd64, linux/arm64
  - Available at `docker run yazeed/proc`

## [1.2.1] - 2026-01-15

### Changed

- Updated dependencies: colored 3.1, sysinfo 0.38, indicatif 0.18, nix 0.31

- Enhanced `--version` output to include repository URL and license

## [1.2.0] - 2026-01-15

### Added

- **ARGS column** in `proc list` output showing command arguments
  - Displays script names for Python/Node processes (e.g., `my_script.py`)
  - Simplifies paths to filenames for readability
  - Enables finding processes by script name: `proc list my_script.py`

### Changed

- Updated dependencies: colored 3.1, sysinfo 0.38, indicatif 0.18, nix 0.31

- Reorganized `proc list` columns: PID, PATH, NAME, ARGS, CPU%, MEM, STATUS
- Improved process identification for interpreted languages (Python, Node, Ruby, etc.)

## [1.1.0] - 2026-01-14

### Changed

- Updated dependencies: colored 3.1, sysinfo 0.38, indicatif 0.18, nix 0.31

- **Breaking:** Renamed `ps` command to `list` for better semantics
  - `ps` remains as an alias for backwards compatibility
- Updated tagline: "Semantic CLI tool for process management. Target by port, process id (PID), name or path."

## [1.0.2] - 2026-01-13

### Changed

- Updated dependencies: colored 3.1, sysinfo 0.38, indicatif 0.18, nix 0.31

- Streamlined README with cleaner structure and code-first approach
- Added Targets section explaining unified `:port`, `PID`, `name` syntax
- Removed "Why proc?" comparison section

### Fixed

- Fixed README filter table incorrectly stating `--in` and `--path` work with `tree` (ps-only)

## [1.0.1] - 2026-01-13

### Fixed

- Fixed outdated error message suggesting removed `proc find --all` command
- Fixed `--cwd` references in help text and documentation (renamed to `--in`)
- Fixed JSON output action field from "find" to "ps"

## [1.0.0] - 2026-01-12

Initial public release.

### Commands

All commands accept **targets**: `:port`, `PID`, or `name` where applicable.

**Discovery** (nouns — observe state)
- `proc on <target>` — Bidirectional port/process lookup
  - `:port` → What process is using this port?
  - `PID` → What ports is this process using?
  - `name` → What ports are these processes using?
- `proc ports` — List all listening ports
- `proc ps [name]` — List processes (filter by name, path, or resources)
- `proc info <target>` — Detailed process information
- `proc tree [target]` — Process hierarchy view
- `proc stuck` — Find hung processes

**Lifecycle** (verbs — change state)
- `proc kill <target>` — Force kill (SIGKILL)
- `proc stop <target>` — Graceful stop (SIGTERM, then SIGKILL after timeout)
- `proc unstick [target]` — Try to recover stuck processes
  - Tries SIGCONT → SIGINT recovery sequence
  - Use `--force` to terminate if recovery fails

### Features

- **Unified targets**: Most commands accept `:port`, `PID`, or process `name`
- **Path filtering**: `--in` and `--path` filters for `proc ps`
- **Resource filtering**: `--min-cpu`, `--min-mem`, `--status` filters for `ps` and `tree`
- **Bidirectional lookup**: `proc on` works both ways (port→process and process→ports)
- **Cross-platform**: macOS (Apple Silicon, Intel), Linux (x86_64, ARM64), Windows (x86_64)
- **Output formats**: Colored terminal output, JSON (`--json`) for scripting
- **Safety**: Confirmation prompts before destructive actions

### Principles

- **Semantic**: Commands mean what they say
- **Explicit**: User intent must be clear
- **Complete**: Cover the whole job, nothing more
- **Fast**: Sub-100ms for all operations
- **Obvious**: If you have to read the docs, we failed

### Values

- **Unified targets**: `:port`, `PID`, and `name` work the same way everywhere
- **Natural grammar**: Nouns to observe, verbs to act
- **Practical simplicity**: Every feature solves a real, repeated problem
- **Easy to remember**: Consistent patterns—know one command, know them all

---

[Unreleased]: https://github.com/yazeed/proc-cli/compare/v2.6.1...HEAD
[2.6.1]: https://github.com/yazeed/proc-cli/compare/v2.6.0...v2.6.1
[2.6.0]: https://github.com/yazeed/proc-cli/compare/v2.5.0...v2.6.0
[2.5.0]: https://github.com/yazeed/proc-cli/compare/v2.4.0...v2.5.0
[2.4.0]: https://github.com/yazeed/proc-cli/compare/v2.3.0...v2.4.0
[2.3.0]: https://github.com/yazeed/proc-cli/compare/v2.2.0...v2.3.0
[2.2.0]: https://github.com/yazeed/proc-cli/compare/v2.1.1...v2.2.0
[2.1.1]: https://github.com/yazeed/proc-cli/compare/v2.1.0...v2.1.1
[2.1.0]: https://github.com/yazeed/proc-cli/compare/v2.0.2...v2.1.0
[2.0.2]: https://github.com/yazeed/proc-cli/compare/v2.0.1...v2.0.2
[2.0.1]: https://github.com/yazeed/proc-cli/compare/v2.0.0...v2.0.1
[2.0.0]: https://github.com/yazeed/proc-cli/compare/v1.14.5...v2.0.0
[1.14.5]: https://github.com/yazeed/proc-cli/compare/v1.14.4...v1.14.5
[1.14.4]: https://github.com/yazeed/proc-cli/compare/v1.14.3...v1.14.4
[1.14.3]: https://github.com/yazeed/proc-cli/compare/v1.14.2...v1.14.3
[1.14.2]: https://github.com/yazeed/proc-cli/compare/v1.14.1...v1.14.2
[1.14.1]: https://github.com/yazeed/proc-cli/compare/v1.14.0...v1.14.1
[1.14.0]: https://github.com/yazeed/proc-cli/compare/v1.13.4...v1.14.0
[1.13.4]: https://github.com/yazeed/proc-cli/compare/v1.13.3...v1.13.4
[1.13.3]: https://github.com/yazeed/proc-cli/compare/v1.13.2...v1.13.3
[1.13.2]: https://github.com/yazeed/proc-cli/compare/v1.13.1...v1.13.2
[1.13.1]: https://github.com/yazeed/proc-cli/compare/v1.13.0...v1.13.1
[1.13.0]: https://github.com/yazeed/proc-cli/compare/v1.12.3...v1.13.0
[1.12.3]: https://github.com/yazeed/proc-cli/compare/v1.12.2...v1.12.3
[1.12.2]: https://github.com/yazeed/proc-cli/compare/v1.12.1...v1.12.2
[1.12.1]: https://github.com/yazeed/proc-cli/compare/v1.12.0...v1.12.1
[1.12.0]: https://github.com/yazeed/proc-cli/compare/v1.11.0...v1.12.0
[1.11.0]: https://github.com/yazeed/proc-cli/compare/v1.10.1...v1.11.0
[1.10.1]: https://github.com/yazeed/proc-cli/compare/v1.10.0...v1.10.1
[1.10.0]: https://github.com/yazeed/proc-cli/compare/v1.9.1...v1.10.0
[1.9.1]: https://github.com/yazeed/proc-cli/compare/v1.9.0...v1.9.1
[1.9.0]: https://github.com/yazeed/proc-cli/compare/v1.8.1...v1.9.0
[1.8.1]: https://github.com/yazeed/proc-cli/compare/v1.8.0...v1.8.1
[1.8.0]: https://github.com/yazeed/proc-cli/compare/v1.7.4...v1.8.0
[1.7.4]: https://github.com/yazeed/proc-cli/compare/v1.7.3...v1.7.4
[1.7.3]: https://github.com/yazeed/proc-cli/compare/v1.7.2...v1.7.3
[1.7.2]: https://github.com/yazeed/proc-cli/compare/v1.7.1...v1.7.2
[1.7.1]: https://github.com/yazeed/proc-cli/compare/v1.7.0...v1.7.1
[1.7.0]: https://github.com/yazeed/proc-cli/compare/v1.6.0...v1.7.0
[1.6.0]: https://github.com/yazeed/proc-cli/compare/v1.5.1...v1.6.0
[1.5.1]: https://github.com/yazeed/proc-cli/compare/v1.5.0...v1.5.1
[1.5.0]: https://github.com/yazeed/proc-cli/compare/v1.4.2...v1.5.0
[1.4.2]: https://github.com/yazeed/proc-cli/compare/v1.4.1...v1.4.2
[1.4.1]: https://github.com/yazeed/proc-cli/compare/v1.4.0...v1.4.1
[1.4.0]: https://github.com/yazeed/proc-cli/compare/v1.3.3...v1.4.0
[1.3.3]: https://github.com/yazeed/proc-cli/compare/v1.3.2...v1.3.3
[1.3.2]: https://github.com/yazeed/proc-cli/compare/v1.3.1...v1.3.2
[1.3.1]: https://github.com/yazeed/proc-cli/compare/v1.3.0...v1.3.1
[1.3.0]: https://github.com/yazeed/proc-cli/compare/v1.2.3...v1.3.0
[1.2.3]: https://github.com/yazeed/proc-cli/compare/v1.2.2...v1.2.3
[1.2.2]: https://github.com/yazeed/proc-cli/compare/v1.2.1...v1.2.2
[1.2.1]: https://github.com/yazeed/proc-cli/compare/v1.2.0...v1.2.1
[1.2.0]: https://github.com/yazeed/proc-cli/compare/v1.1.0...v1.2.0
[1.1.0]: https://github.com/yazeed/proc-cli/compare/v1.0.2...v1.1.0
[1.0.2]: https://github.com/yazeed/proc-cli/compare/v1.0.1...v1.0.2
[1.0.1]: https://github.com/yazeed/proc-cli/compare/v1.0.0...v1.0.1
[1.0.0]: https://github.com/yazeed/proc-cli/releases/tag/v1.0.0
