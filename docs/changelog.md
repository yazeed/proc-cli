---
layout: page
title: Changelog
description: "Release history for proc."
permalink: /changelog
---

<!-- From CHANGELOG.md by scripts/changelog_site.py: edit CHANGELOG.md, not this part -->

## 2.6.1 — 2026-12-29

**Added**

- **Install with winget on Windows: `winget install yazeed.proc-cli`.** Each new version reaches winget once its moderators accept it. Nothing changed in proc
- **Blog post: [What's new in proc-cli 2.6: your habits from other tools get proc's spelling](https://proc-cli.com/posts/whats-new-in-proc-2-6/).** What 2.6.0 does when you type an `lsof`, `kill -9`, `ps aux`, `pkill` or `taskkill` habit, and what it means for scripts (nothing to change yet) and for coding agents. Nothing changed in proc
- **A privacy page: [proc-cli.com/privacy](https://proc-cli.com/privacy).** proc-cli never connects to the network and keeps no record of what you run; the page also covers the website and the install channels. Nothing changed in proc

**Changed**

- **The agent skill reads less about your other processes.** It targets a port or PID before a name, and a name before a full listing, and narrows listings with `--in`, `--by` or `--limit`, so less of other programs' command lines, which can hold request data, reaches the agent. Nothing changed in proc
- **The Claude plugin installs from `skills/proc-cli/` and has a README** saying what it runs (only `proc` commands, and changing ones only after a preview and your yes) and what it sends or fetches (nothing). `npx skills add yazeed/proc-cli` and links to the skill are unchanged, and installs no longer include the maintainers' test files. Nothing changed in proc
- **The README is shorter:** what proc-cli does, where it runs and how to install it, with the flags, exit codes and JSON on [the commands page](https://proc-cli.com/commands). Docker Hub shows all of it again, and the out-of-date SafeSkill badge is gone. Nothing changed in proc
- **Dependency updates:** patch releases of `bitflags`, `libc`, `proc-macro2`, `rustix`, `serial2`, `smallvec`, `syn` and `thiserror`. Building from source still needs Rust 1.88 or later
- **Release and test tooling:** GitHub Actions updates, a longer time limit for the FreeBSD build, test data with generic names, and a channel check that reports the skill's security audits. Nothing changed in proc

**Fixed**

- **A target that matches nothing is reported even when another matched only proc's own shell.** From zsh, `proc kill zsh my-typo` said only that zsh was left out; it now also says `No process found matching 'my-typo'`, and `--json` lists both in `not_found`. The same goes for `stop`, `on` and `why`; the exit code (2) is unchanged. Human output no longer prints a warning above an error that says the same
- **`proc for` on FreeBSD and NetBSD says when the system hides open files from users other than root,** instead of `No process found`: it exits 3 with `reason: "permission_denied"` and `proc can't see which processes have files open: this system shows them only to root (…)`. On FreeBSD that is `security.bsd.unprivileged_proc_debug=0`, or a jail without `allow.unprivileged_proc_debug`; run `proc for` as root there. Default settings are unchanged
- **FreeBSD: `pkg install proc-cli` works** from the `latest` package branch. [The install page](https://proc-cli.com/install) shows how to switch to it until the default `quarterly` branch has it in 2027Q1. Nothing changed in proc
- **The demo and the JSON examples are current.** The README's GIF and the home page's video show 2.x output (they showed 1.14.5), and the JSON examples read `processes`, every process on the port, instead of `process`, which is only the one with the lowest PID. Nothing changed in proc
- **The skill page no longer says the skill passes all three security audits;** it links their current verdicts. Nothing changed in proc

## 2.6.0 — 2026-12-15

**Added**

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

**Changed**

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

**Deprecated**

- **Four short flags and one exit code change in 3.0.0.** All work as before throughout 2.x. The four flags print a `note:` naming what to write, with your own value (stderr, never with `--json`):
  - **`-n` in `watch`, `top` and `wait`:** write `--interval`. In 3.0.0 `-n` means `--limit`, as in `list`, and the interval has no short letter
  - **`-l` in `watch`, `top` and `w`:** write `--limit`. 3.0.0 stops using `-l` for it
  - **`ports -l`:** write `--local`. 3.0.0 stops using `-l` for it
  - **`list -p` and `ps -p`:** write `--path`. 3.0.0 stops using `-p` for it, and a `--path` that does not exist will exit 4, as `--in` does. For a PID, use `proc info 3000`
  - **`proc list <name>` that matches nothing:** exits 0 today and will exit 2

**Removed**

- **The Nix flake no longer builds for Intel Macs.** `nix profile install github:yazeed/proc-cli/v2.5.0` keeps working; get later versions from Homebrew, the release binary, PyPI, npm or cargo. Nothing changed in proc

**Fixed**

- **Control characters in a word you type are written out, not sent to your terminal:** messages show `No process found matching 'a\x1b[31mb'`. JSON keeps the word as typed in `not_found`, and exit codes and `reason` values are unchanged. **Library API:** `ProcError`'s messages escape, while its variants still hold the word as typed
- **`kill -s HUP 1234` no longer tells you to run `proc kill 1234`,** which would send KILL. STOP and CONT now name `proc freeze` and `proc thaw`, TERM names `proc stop`, and other signals get no tip. `netstat -nr`, `netstat -L` and `netstat -s` no longer point at `proc ports`
- **Windows: a process whose parent had exited is no longer shown under an unrelated newer process** that reused the parent's PID, in `tree`, `why`, the card, the tables or `--parent`. It now has no `parent_pid` or `parent_name`
- **The command links on [proc-cli.com/commands](https://proc-cli.com/commands) open each command's page** instead of "page not found". Nothing changed in proc

**Security**

- **serde_json is updated to 1.0.157,** fixing [RUSTSEC-2026-0649](https://rustsec.org/advisories/RUSTSEC-2026-0649) and [RUSTSEC-2026-0650](https://rustsec.org/advisories/RUSTSEC-2026-0650). proc only writes JSON, so neither reached anyone running it

## 2.5.0 — 2026-11-17

**Added**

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

**Changed**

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

**Deprecated**

- **2.5.0 is the last release the Nix flake builds on Intel Macs.** `github:yazeed/proc-cli/v2.5.0` stays their last flake install; get later versions from Homebrew, the release binary, PyPI, npm or cargo. Nothing changed in proc

**Fixed**

- **A program proc can't start is now named,** as in `Failed to run taskkill: ...`
- **The Nix flake builds on Intel Macs again:** `nix run github:yazeed/proc-cli` had failed there. Nothing changed in proc
- **The README's Nix install command installs a release,** not unreleased code. Nothing changed in proc
- **The apt repository updates with each release** instead of keeping the previous version. Nothing changed in proc
- **The website's commands read in full on a phone,** wrapping instead of being cut off, and seven commands in two posts' tables that failed when copied now work. Nothing changed in proc
- **The docs now match what proc does.** `orphans` lists every process whose parent is PID 1, including ordinary macOS apps, so narrow it with `--in` or `--by`; `free` sends SIGTERM, then SIGKILL after up to 5 seconds; `unstick`'s SIGINT ends most programs; and `in` and `--in` include every folder below. Exit codes, `not_found`, what the skill requires (proc 2.4) and other details are corrected too. Nothing changed in proc

## 2.4.0 — 2026-11-11

**Added**

- **NetBSD's pkgsrc, `sysutils/proc-cli`.** pkgsrc imported proc 2.2.0 on 2026-11-04, from the pkgsrc-wip package, which is gone. Each release now goes to pkgsrc as a diff a pkgsrc developer commits (RELEASE.md, "After the tag: pkgsrc"); the README and the install page name the package

**Changed**

- **A name that matches a process proc runs under says so, instead of leaving it out without a word.** Name targets and `--by` skipped proc itself and the processes it runs under (its shell, the agent that ran it, up to 10 levels) and said nothing: from zsh, `proc by zsh` listed every zsh but the user's own, over ssh `proc by sshd` found no sshd, and `proc kill zsh` gave no sign of the shell it spared. proc itself is still never a match. The commands that only read (`by`, `list`, `in`, `info`, `why`, `on`, `tree`, `watch`) now list such a process when its name matches, and say so after the list: `ℹ Includes zsh (PID 81340), which runs this proc`. `--cmd`, the commands that act (`kill`, `stop`, `freeze`, `thaw`, `unstick`) and `wait` (which would wait for a process that can't end while proc runs) leave it out and name it: `⚠ Left out: zsh (PID 81340), which runs this proc`. Under `--cmd` such a process counts only when its name matches, or its executable or argv[0] exactly: its command line holds proc's own arguments (`sh -c 'proc by --cmd X'` has `X` in it), so a hit there alone is no match, as before, and `--cmd` searches run through a shell report nothing about it. When every match was left out, the error is exit 2, `reason: "ruled_out"`, `sshd (PID 1329) matches 'sshd', but proc runs under it, so it's left out` (it was `No process found matching 'sshd'`), and `wait` returns at once. In JSON, every process object for a process proc runs under, in every command, has `"runs_proc": true` (absent on every other), and a document or error whose name left processes out has `left_out`, `[{"pid", "name"}]`; both keys are added, no other changes. `unstick` with targets that match nothing now answers as `kill` does (a port another user's process holds is exit 3, a name that matched only proc's ancestors the error above), not always `No process found`. **Library API:** `Process` has a new public field `runs_proc` (struct literals of it need the field); `Ancestor`, `Ancestors`, `NameLookup`, `Process::lookup_name`, `proc_cli::core::lookup_target`, `ProcError::AncestorsOnly` and `ProcError::left_out` are new (`ProcError` is not `#[non_exhaustive]`, so an exhaustive `match` on it in library code must handle the new variant); `Resolved` gains `left_out` and `included` (struct literals need them) and the methods `note` and `left_out_ancestors`; `nothing_resolved` takes the left-out processes as a third argument; `Printer::with_left_out` and `Printer::note` are new; `resolve_targets` keeps such a process (marked) and `resolve_targets_excluding_self` leaves it out; `Process::find_by_name` still leaves such processes out without saying so, and a name whose only matches were such processes is `ProcessNotFound` there, without the count of command lines that `NameNotFound` carries

- **The Docker image is a static binary on distroless.** It was the glibc binary on `debian:bookworm-slim`, whose packages Docker Scout flagged with 53 known vulnerabilities on 2.3.0 (6 high: util-linux, perl, glibc, zlib), none of them in proc and none fixed in Debian yet. The image is now the static musl build, the same one the Linux release binaries are, on `gcr.io/distroless/static-debian13`, which holds no shell and no package manager. `docker run --rm -it --pid=host --net=host yazeed/proc-cli` works as before, as root, on linux/amd64 and linux/arm64. **What changes:** there is no shell to `docker exec` into or to give `--entrypoint sh`, and no `apt-get` for an image built `FROM` it; `COPY --from=yazeed/proc-cli /usr/local/bin/proc` now works in any Linux image, since the binary needs no C library. A process's user is named from the image's `/etc/passwd`, which now lists root, nobody and nonroot only, so with `--pid=host` other host users show as their number (as they did whenever Debian's list had no such ID)

- **Every action and base image is pinned, and Dependabot moves the pins.** `ci.yml` used floating tags (`actions/checkout@v4`, `dtolnay/rust-toolchain@stable` and four more); they are pinned to commit SHAs with the version in a comment, as the release workflows were. The Dockerfile's `rust:1-alpine` and `gcr.io/distroless/static-debian13` are pinned to digests. `.github/dependabot.yml` opens weekly pull requests that move them (`winget-releaser` stays on its commit until the first automated winget update)

- **The release's dry run builds the new version's nixpkgs, FreeBSD and pkgsrc packages before the tag.** Those three jobs download the release's source from GitHub, which has none until the tag exists, so a dry run built the last release instead, and the new version's packaging was first tried by the tag's own run (2.4.0's dry run, started after the version bump, failed all three on a 404). A dry run now gives them a tarball of its checkout (`git archive --prefix=proc-cli-X.Y.Z/`), which holds what GitHub's download of the tag will: for 2.3.0 the two gave the same Nix source hash. RELEASE.md runs that dry run after the release commit and tags the commit it tested. A tag's run downloads from GitHub, as before

- **The release commits its package files to main itself.** The nixpkgs, FreeBSD and pkgsrc jobs write the files submitted for the release (`package.nix`, the port's and the package's files with their checksums), and RELEASE.md had the maintainer download them from the run and commit them by hand after every release. They can't be in the release commit: their checksums are of the tag's download, which holds that commit's ID (GitHub's v2.3.0 tarball names commit 9ca5022). A new last job, `commit-package-files`, commits them to `main` as `chore: package files for vX.Y.Z`, each job's files only when that job passed; a dry run shows the change and commits nothing

- **A build on a system proc doesn't support says so.** proc reads processes, ports and open files with code for macOS, Linux, Windows, FreeBSD and NetBSD. Built anywhere else, illumos (SmartOS, OmniOS) for one, it failed with ``cannot find value `ports` in this scope``, which named no cause. The build now stops first with "proc supports macOS, Linux, Windows, FreeBSD and NetBSD, and this system is not one of them". ROADMAP.md lists illumos as a candidate

**Fixed**

- **`proc for` finds open files on Linux without lsof.** It asked `lsof` which processes had the file open, and where lsof was missing (the Docker image, minimal containers and servers) it found none and said "No process found", exit 2, though processes held the file. On Linux proc now reads `/proc` itself, for every way lsof reports a file in use: an open descriptor, the working directory, the root directory, the executable and a file mapped into memory. On macOS (lsof), FreeBSD and NetBSD (fstat), a missing program is an error that names it, exit 4 (`not_supported`), not an empty answer
- **A port another user's process holds is in use, not "not found".** On Linux and macOS, as a user other than root, proc can't trace another user's socket to its process, and it left those sockets out: `proc on :80` with root's nginx on port 80 answered "No process listening on port 80", exit 2, `proc free :80` called the port already free, and `kill`, `stop`, `freeze`, `thaw`, `info`, `why` and `wait` said the target was not found. The socket tables (Linux's `/proc/net`, macOS's `netstat`) list every listening socket, so proc now checks them when it finds no holder: a port something listens on is "Port 80 is in use, but proc can't see which process holds it: it belongs to another user", exit 3 (`reason: "permission_denied"`, with `sudo proc <command>` as the way to see it), and among several targets the warning says that instead of "Not found". **This changes an exit code in a minor release:** a script that read exit 2 as "the port is free" for such a port now gets 3, which is the bug fixed. A port nobody holds is exit 2 as before. FreeBSD's and NetBSD's `sockstat` lists every user's sockets too, unless the system hides other users' (FreeBSD's `security.bsd.see_other_uids=0`, NetBSD's `security.curtain=1`): there proc answered "No process listening", exit 2, and `free --dry-run` called the port already free. As a user other than root on such a system proc now says it can't tell, "proc can't tell whether port 22 is in use: this system hides other users' sockets (security.bsd.see_other_uids=0)", exit 3, `permission_denied`. Tested as a user against root's sshd on FreeBSD 15.1 and NetBSD 11.0, with the setting off (the holder is named, as before) and on. Windows lists every socket with its process to every user (tested as a standard user against administrator and system listeners), so nothing changes there. **Library API:** `ProcError::PortUnseen(UnseenPort)` is new (an exhaustive `match` on `ProcError` in library code must handle it), with `proc_cli::core::UnseenPort` (the port and why) and `proc_cli::core::Unseen` (`OtherUser`, or `Hidden` with the setting); `PortInfo::holders_seen` and `PortInfo::unseen` are new, `Resolved` gains `unseen` (struct literals of it need the field), and `proc_cli::core::nothing_resolved` is new
- **`proc ports` says which ports it leaves out.** The list leaves out ports other users' processes hold, since proc, when it isn't root, can't see their sockets, and it didn't say so. On Linux and macOS a line after the table now names them, `⚠ 2 ports in use by other users' processes, which proc can't see: 22, 80 (run with sudo to see them)`, and the JSON gains `unseen_ports` (`[]` for none; an added key, the others unchanged). It's left out with `--by`, `--in`, `--exposed` or `--local`, which proc can't apply to a holder it can't see; `--range` applies. On FreeBSD and NetBSD set to hide other users' sockets, proc can't name the ports it leaves out, and a line says why the list may be short, `⚠ This system hides other users' sockets (security.bsd.see_other_uids=0), so the list has only your own processes' ports (run with sudo to see them all)`, with `hidden_by` in the JSON (the setting; absent where nothing hides them or proc is root). **Library API:** `PortInfo::listening_unseen` is new
- **`proc ports` on Windows names every holder.** Most rows read "unknown" (`svchost.exe`, `System`, `sshd.exe`), as administrator too, while `proc on` named the same processes. A process listening on IPv4 and IPv6 has a row for each, so its PID was looked up twice, and the process library proc uses drops a process from the answer when one lookup asks for its PID twice. Elsewhere the socket table's own name stood in, so only Windows showed it. Each PID is now looked up once
- **On FreeBSD and NetBSD a daemon that rewrites its title is named after its program.** proc named sshd `sshd [listener] 0 of 10-100 startups`, in every command and as root too, and `proc by sshd` didn't find it: the name came from the process's argv[0], which sshd rewrites into a status title. When argv[0] is a title (it has a space, or starts with `-` as a login shell's does), proc now takes the kernel's name for the process, as `ps -o comm` does, and as proc already did on Linux and macOS
- **The documented `docker run` finds the processes of users other than root.** It was `docker run --rm -it --pid=host --net=host yazeed/proc-cli`, and Docker drops `SYS_PTRACE`, without which root in the container cannot read the sockets and open files of another user's process: `proc on :4799` answered "No process listening on port 4799" while a dev server held it, and `proc for` found no holder. The command now adds `--cap-add SYS_PTRACE --security-opt apparmor=unconfined` (README, install page; Docker Hub shows the README): on a host with AppArmor, as Ubuntu and Debian are, Docker's default profile blocks the reads even with the capability. Measured on GitHub's Ubuntu runner, with the listener as the runner's own user: no flag and the capability alone found no holder, both flags found it. The image's CI check, which runs as that user, found it
- **`proc for` leaves proc itself out.** Asked about the directory it runs in (`proc for .`), it listed its own process, since its working directory is that directory; every other lookup leaves proc out, and this one does too
- **The apt repository gets the release's packages.** On the 2.3.0 release it kept listing 2.2.0. A Pages deploy is named after its commit, and Pages keeps the first deploy of a commit: the release commit's push to main deployed the site before the release had its `.deb` files, and the release's own deploy of the same commit, which had them, changed nothing. The push of a release commit (`chore: release v…`) no longer deploys; the release does, once its packages exist. 2.3.0's packages were added by the next push to main
- **The release's FreeBSD port job installs its tools again.** It moved pkg to the `latest` branch by adding a second repository, `FreeBSD`, beside FreeBSD 15's own `FreeBSD-ports`, both with the same packages. Once a new pkg was out, `pkg install` tried to upgrade pkg from one and found it current in the other, again and again, for an hour, until the job was killed (2.4.0's dry run); the release would have stopped there too. The job now moves `FreeBSD-ports` itself to `latest`. Checked in the same VM: pkg upgrades itself once, and the port builds, installs and runs
- **The FreeBSD and pkgsrc jobs build with the crates the release locks.** Both extracted the source with the last release's crate list, then wrote the new one and built in the same work directory: pkgsrc's build failed (2.4.0's `Cargo.lock` locks itoa 1.0.19, the directory had 1.0.18), and FreeBSD's passed while compiling the old crates, so it didn't test the files it filed. Both now extract again after writing the list. Found by the dry run that builds the new version (above), before the tag; the tag's run would have failed the same way
- **Two tests no longer fail on a busy machine.** `coloured_text_is_the_plain_text_plus_escape_codes` compared the table header of two runs of `proc list -v`, but a column is as wide as its widest cell, and for an instant the listener was in "disk wait", which widened STATUS by one (CI, Linux). It now runs the pair until both print the same cells, then the whole text must match, spacing and all. `uptime_is_reported_in_seconds` allowed 2 seconds counted from when proc ended, and under the suite's load one `proc info` took up to 7 seconds (2 failures in 5 runs on macOS); it now checks that proc read the uptime while it ran. Both still fail on the bug each guards against (checked by planting one). Nothing changed in proc

**Security**

- **The install script checks what it downloads.** `install.sh` installed the binary it downloaded without checking it. It now compares the file's SHA-256 with the release's `checksums.txt` and installs nothing on a mismatch, or when the file has no entry there, using the tool the system has: `sha256sum` (Linux), `shasum` (macOS), `sha256` (FreeBSD and NetBSD) or `openssl`. It also reads the latest version from where `github.com/yazeed/proc-cli/releases/latest` redirects, not from GitHub's API, which allows 60 requests an hour per address without a token, so the script failed on busy shared networks. Tested on macOS, on Alpine and Debian on x86_64 and arm64, and the checksum on FreeBSD 15.1 and NetBSD 11.0. The script is served from `main`, so this applies as soon as it is pushed, not at the next release

## 2.3.0 — 2026-11-03

**Added**

- **`tree`, `why`, `wait` and `unstick` return whole process objects.** Their JSON carried a subset of a process's fields. Each process object they print keeps every key it had, with its name, type and position, and gains the fields it lacked after them, absent where the OS gives no value: `exe_path`, `user`, `parent_pid`, `start_time`, `parent_name`, `cpu_time_secs`, `open_files` and `child_count` in all four; `cwd` and `command` in `tree` (nodes and `--ancestors` chain) and in `wait` and `unstick`; `cpu_percent` and `memory_mb` in `why` (process and ancestry entries), `wait` and `unstick`; `status` and `uptime_secs` in `wait` and `unstick`. A `wait` process that exited carries the last reading proc had of it before it went, and a still-running one the reading taken when `wait` began. Human output is unchanged. **Library API:** none; the shared fields are a crate-private struct
- **Three more process statuses: `idle`, `starting` and `disk_wait`.** proc folded every status it did not name into `unknown`; these three are now told apart, in JSON (`status`), in the card (`Status: idle`, `starting`, `disk wait`), in the tables (`Idle`, `Starting`, `Disk wait`) and in `--status`. `idle` is a Linux idle kernel thread (state `I`). `starting` is a process still being created by `fork` (state `SIDL`) on macOS, FreeBSD and NetBSD, where the same sysinfo status means this, not an idle thread. `disk_wait` is Linux uninterruptible sleep (state `D`, waiting on the disk or other I/O that a signal cannot cut short). They used to read `unknown`, so **a script that matched `"unknown"` for such a process now sees `"idle"`, `"starting"` or `"disk_wait"`**; every other status is as before (the rest of sysinfo's statuses, such as tracing, still read `unknown`). `--status` takes `idle`, `starting` and `disk-wait` (`disk_wait` too) on `list`, `by`, `in`, `for` and `tree`; `proc stuck` still treats a process in disk wait as blocked, as before. **Library API:** `ProcessStatus` gains `Idle`, `Starting` and `DiskWait`, and `StatusFilter` gains `Idle`, `Starting` and `DiskWait`: code that matches either enum exhaustively must handle them.
- **A process's JSON names its parent, counts its children and gives its CPU time and open files.** Every process object (`list`, `by`, `in`, `for`, `info`, `on`, `orphans`, `stuck`, `watch`, and the other commands that print one) gains four optional keys: `parent_name` (the parent's name, as `name` records it), `child_count` (how many processes have it as their parent, `0` for none), `cpu_time_secs` (whole seconds of CPU time used so far) and `open_files` (how many files it has open). A value the OS does not give is an absent key, never `null`: `open_files` is absent on Windows (sysinfo counts every kernel handle there, not only files), on NetBSD without procfs mounted, and for another user's process on macOS, where `cpu_time_secs` is absent too (and for a Windows process proc cannot read); `parent_name` is absent when the parent has exited. The two that need other processes are filled from the process table every lookup already reads, so `proc info <pid>` costs about 7 ms more and `proc list` about 1 ms (measured best of 21 on a loaded Mac, 269 to 276 ms and 314 to 315 ms), and `cpu_time_secs` reads NetBSD's kernel counter as the CPU percentage does. Human output is unchanged for now. **Library API:** `proc_cli::core::Process` has four new public fields (`parent_name`, `cpu_time_secs`, `open_files`, `child_count`), so code that builds a `Process` with a struct literal needs them (all `None` for an unknown value)
- **An apt repository for Debian and Ubuntu, at https://proc-cli.com/apt.** The `.deb` files were only on the releases page, so `apt upgrade` never updated them. The repository holds the same files for x86_64 and ARM64, signed (key `19AD 1FFA 67E9 0A13 9579 7473 DC42 B7C2 51B0 33F3`), and every release adds itself, so after adding it once `apt upgrade` keeps proc current. https://proc-cli.com/apt/ gives the commands. The site and the repository now deploy together from `.github/workflows/pages.yml`, which builds the repository from the release files after checking them against `checksums.txt` (`pkg/apt/build-repo.sh`), so no binaries are kept in git. Tested in Debian 13 and Ubuntu 24.04: install, upgrade to a newer version, and refusing a tampered repository or a wrong key
- **winget, `winget install yazeed.proc-cli`.** The first version is submitted (microsoft/winget-pkgs#469298) and has passed winget's validation, install test and antivirus scan; it waits for a moderator. Once it is merged, each release opens the pull request for its own version. The manifests are in `pkg/winget/`
- **Fedora, RHEL and its rebuilds, and Amazon Linux, `dnf copr enable yazeed/proc-cli`.** COPR builds proc 2.2.0 from source for Fedora 43, 44, 45 and rawhide and for EPEL 9 and 10 (RHEL, AlmaLinux, Rocky) and for Amazon Linux 2023, on x86_64 and ARM64, and Fedora's new releases join by themselves. Installed and run from the repository in Fedora 44, EPEL 9 and 10, and Amazon Linux 2023. Every release now builds itself there: the release workflow sends the version to the project's webhook, COPR makes the source RPM with `pkg/copr/sources.sh` (the spec at that version, the tag's tarball and the vendored crates) and the job fails if the build does. `pkg/copr/srpm.sh` builds the same source RPM locally. On Amazon Linux, whose Rust RPM macros are an older generation, the spec builds with cargo directly
- **Ubuntu, `ppa:yazeedaloyoun/proc-cli`.** proc 2.2.0 is published for Ubuntu 22.04, 24.04, 26.04 and 26.10, on amd64 and arm64, built by Launchpad from source with the crates vendored (it builds without network) and Rust 1.91 on the first two, whose default Rust is older than proc needs. The source packages are signed with the maintainer's key, which stays on the maintainer's machine, so each release uploads them with one command there (`pkg/ppa/release.sh`, RELEASE.md "After the tag: Ubuntu PPA")
- **Packaging for a FreeBSD port**, in `pkg/freebsd/`. The port (`sysutils/proc-cli`) builds, passes the ports tree's checks and runs from its package on FreeBSD 15.1. It goes through FreeBSD's review before it is published
- **The release checks every credential before it publishes anything.** A new first job tries each secret the release uses (the Homebrew, Scoop and winget tokens, the Docker Hub login, the apt signing key and the COPR webhook) and reads when each expires: an invalid or expired one stops the release, and one that expires within 30 days is a warning. The dry run runs it too, so RELEASE.md's first step catches a token that needs renewing before the tag. No expiry date is stored: GitHub reports a token's own
- **PyPI, `pip install proc-cli` (also `pipx install proc-cli` and `uv tool install proc-cli`), from 2.3.0.** proc was not on PyPI. Each release publishes five wheels (macOS on Apple silicon and Intel, Linux on x86_64 and ARM64 for glibc and musl, so Alpine too, and Windows on x86_64), each holding the very binary the GitHub release has, so no Python code runs and nothing is built twice: `pkg/pypi/build-wheels.py` repacks the five binaries `build-release` already built and checked, as the `.deb` and `.rpm` files do. The release publishes them through PyPI trusted publishing (no token), and only after each wheel has been installed with pip on its own OS (Ubuntu x86_64 and ARM64, Alpine, macOS arm64 and Intel, Windows) and printed the release's version. Checked on 2.2.0's binaries: `twine check`, the RECORD hashes, and installs in a venv on macOS arm64 and in Debian-based Python images (arm64 and amd64) and Alpine
- **Every port says whether it is reachable from the network.** Each port object in JSON gains `exposure`: `"local"` when the port is bound to loopback only (`127.0.0.1`, `::1`), and `"exposed"` for all interfaces (`0.0.0.0`, `::`), any other address, or no known address, the same split as `is_local()` and `is_exposed()`. It sits on every port object, as in `ports` and `on <pid>`. Only a key is added: none is renamed, removed or retyped, and human output is unchanged for now. **Library API:** `PortInfo::exposure()` returns the new `Exposure` enum (`Local` or `Exposed`, re-exported from `proc_cli::core`), and `PortInfo::exposure_words()` returns the words people read (`this machine only`, `all interfaces, reachable from the network`, `network address <addr>`). `PortInfo` serializes by hand, with the same fields in the same order and `exposure` last, so struct literals of `PortInfo` need no change
- **`proc on` reports the connections to a port.** `proc on :3000 --json` gains `exposure` (`"local"` or `"exposed"`, next to `address`, the first holder's) and `connections`: `total`, `by_state` (`established`, `close_wait`, `time_wait` and so on) and `peers`, each with the `holder_pid` whose socket it came in on, its `state`, the client's `remote_address` and `remote_port` and, when the client is a process on this machine, its `peer` (`pid`, `name`). `peers` lists 50 at most and `peers_truncated` says the list was cut. Each port object of `on <pid>`, `on <name>` and several targets gains `connections` with `total` and `by_state` only, counting the connections that came in on that process's own sockets, so two processes holding one port number each get their own share. A port with none has `total: 0`; where proc reads none (FreeBSD and NetBSD) the key is absent, never `null`. Only keys are added. The connections are read with every holder of the port, so a `0.0.0.0` holder cannot take another holder's connections, and in the background while the CPU is measured: `proc on :<port>` and `proc on <pid>` stay within 0.02 s of 2.1.1's 0.34 to 0.38 s (best of 3, release builds, macOS, a listener with 7 connections). The socket table is read once per command, not once per port. **Library API:** new in `proc_cli::core::connections` (all re-exported from `proc_cli::core`): `connections_to(port, holders, peer_limit)` and `connections_for(ports, peer_limit)` (several ports from one reading), and the `Connections`, `Peer` and `PeerProcess` types they return
- **One set of JSON names: the receipt lists `processes`, and counts and durations are named the same way everywhere.** The JSON said the same thing two or three ways, so a script that read more than one command had to learn each. The names now follow one rule: a list's key says what is in it; a count is `count` for the main list and `<list>_count` for another list beside it, or `<outcome>_count`; a duration ends in `_secs`; one key never means a list in one command and a number in another. Every new key is added after the existing ones of its object, and every old key keeps its name, type, position and presence, so 2.x scripts keep working. What is new: the receipts of `kill`, `stop`, `freeze`, `thaw`, `stuck --kill` and `orphans --kill` (`--yes --json`) gain `processes`, every process acted on, in the order of the preview (the targets as typed, then PID ascending), each a whole process object with `outcome` (`"succeeded"` or `"failed"`, and `error` on a failure, the text `failed[].error` has) and `count`; the receipt of `free` gains `processes` (the holders it stopped, each with `outcome`) and `count`; `info` gains `count`; `wait` gains `count`, `elapsed_secs`, `targets` (the targets as a list, as typed) and `exited[].exited_after_secs`; `unstick` gains `count`, `recovered_count`, `not_stuck_count`, `still_stuck_count`, `terminated_count` and `failed_count`. `succeeded`, `failed`, `succeeded_count`, `failed_count` and `results` stay and are not deprecated. A test reads the `--json` of every command and checks it against the rule, with an explicit list for the deprecated names. A port row keeps `process_name` and `pid` (the rule prefixes a field about something else). `skills/proc-cli/reference.md` has every shape. **Library API:** new `Printer::with_processes(&[Process])`, which gives the receipt of `print_action_result` and `print_action_result_as` the preview's list to follow; without it the receipt lists the succeeded processes, then the failed ones. The two methods keep their signatures.

**Changed**

- **`proc on` prints one card for a process, by port, PID or name.** The three views printed different things under different labels: by port, a short block with the directory, `Listening:` and `Resources:`; by PID or name, `is listening on:` followed by "No listening ports" for a process with none, and no command line or parent. Now each process gets the card: `Process:`, `Command:`, `Directory:`, `Path:`, `User:`, `Parent:` (name and PID), `Status:`, `Resources:` (CPU, memory, CPU time, open files), `Started:` (with uptime, replacing `Uptime:`), `Children:`, `Listening:` (every port, with TCP, the address and who can reach it) and `Connections:` (a count by state, then 5 peers and `… and N more (-v for all)`). A line is left out when the OS does not give the value. The headline by port is `✓ Port 3000 is used by 1 process`, or `by 2 processes`, with `, reachable from this machine only` or `, reachable from the network` added when every holder is bound alike; by PID it is `✓ node (PID 1234)`; by name `✓ 2 processes named 'node'` (`matching` with `--cmd`). A process that listens on nothing shows `Listening: none`. `-v` prints every value whole instead of cutting it to the terminal width, and lists every connection; `--help` gains `proc on 1234`. Exit codes and `reason` values are unchanged, and so is the JSON apart from the added keys. The directory and path, once `-v` only for a PID, are always shown. **Library API:** a new public module `proc_cli::ui::card` draws the card: `write_card(out, process, ports, opts)` writes it, `CardPort { port, connections }` is a listening port with the connections to it, and `CardOptions { verbose, width, now_secs }` says how it is drawn. `ports` is an `Option`: `None` means the ports are not known and leaves out `Listening:` and `Connections:`, `Some(&[])` prints `Listening: none`.
- **`proc info`, `proc for` (one hit) and `proc why` print the same card as `proc on`.** `info` printed `Name:`, `PID:`, `Parent PID:`, `Status:` and `CPU:` in a layout of its own; `for` with one hit printed a shorter block with `Uptime:`; `why` printed the ancestry and nothing else about the target. Now each shows the card (`Process:`, `Command:`, `Directory:`, `Path:`, `User:`, `Parent:`, `Status:`, `Resources:`, `Started:`, `Children:`, `Listening:` and, for a process that listens, `Connections:`). `info` starts with `✓ python3 (PID 39158)` like `on <pid>` (it was `✓ Process 39158`), `for` keeps `✓ Found 1 process for ./server` above the card, and `why` prints the card under its ancestry chain, which no longer has the `dir: <cwd>` line under the target (the card's `Directory:` says it). `why <pid>` now waits 0.2 s for the CPU reading the card's `Resources:` needs (0.108 s before, 0.319 s after on macOS, best of 7, release builds); the ports and connections are read during that wait, and a port target reads the socket table once (`why :3000` ran `lsof` 4 times, now 2: the listing and the connections). A process that listens on nothing shows `Listening: none` and no `Connections:`. `-v` prints every value whole and every connection instead of cutting values to the terminal width (it used to add the command line in `info` and `for`, which the card now always shows). Several hits in `for` keep the table. `--json` only gains keys: each process in `proc info --json` has `ports`, the ports it listens on, each with `exposure` and `connections` (`total` and `by_state`, as `on <pid>` gives them), or an empty list; `for` and `why` JSON are unchanged by this entry. Exit codes and `reason` values are unchanged. When the OS gives no port table (for example macOS without `lsof` on the PATH), the card leaves out `Listening:` and `Connections:` rather than say `none`, `info --json` and `for --json` have no `ports` key, and the command still works. The listening ports and their connections are read while the CPU is measured, so `proc info` takes as long as before
- **Every process table shows the user, the uptime and the command.** `list`, `by`, `in`, `for` (several hits), `orphans`, `stuck`, `watch` and the list in front of every `--dry-run` and every `[y/N]` question each had their own columns (`PID DIR NAME ARGS CPU% MEM STATUS`, with UPTIME only on terminals 100 columns wide or more) and `-v` printed a block of lines under each process. Now they print one table, `PID NAME USER CPU% MEM UPTIME COMMAND`: UPTIME is there at any terminal width, USER and COMMAND are new, and a value proc cannot read is `-`. COMMAND is the whole command line (it was ARGS: the arguments, with paths shortened to file names) and takes the width the other columns leave, ending with `…` where it is cut; every other column keeps its width. With `--in`, DIR is the second column (`PID DIR NAME ...`), cut in the middle before it takes more than a third of the line. `-v` keeps the table and adds `PPID STATUS DIR`, cutting nothing (the block layout under each process is gone, and so is the `exe:` line: the path is in `proc info`); `--wide` prints the directory and the command whole. STATUS and DIR left the default table (`-v` has them). The dry-run table and the list before a question print the command line whole at any width, since the person reading it is approving exactly those processes; they used to be one line per process (`→ node [PID 42] - CPU: 1.5%, MEM: 12MB`) for `kill`, `stop`, `freeze`, `thaw` and `free`. `watch` draws the same table (its header and keys are unchanged, and its one-shot form without a terminal now takes `--wide` and `--in` like the other views). JSON is unchanged. **Library API:** `proc_cli::ui::table` is new (`process_table`, `TableLayout`, `Screen`), `Printer` gains `scoped_to_dir` and `print_processes_to_approve`, and `process_table_budget` and `ProcessTableBudget`, which sized the old columns, are deprecated (nothing uses them now) and removed in 3.0
- **`proc ports` shows what each listener is.** The table was `PORT PROTO PID PROCESS ADDRESS` with the executable's path on a line of its own under `-v`; it is now the shared table `PORT PROTO ADDRESS EXPOSURE PID NAME UPTIME COMMAND`. EXPOSURE is `local` or `exposed`, the words the JSON uses; NAME is the one name every view shows; UPTIME and COMMAND are the holder's, and COMMAND takes the width the other columns leave and ends with `…` where it is cut. `-v` adds `USER MEM` and the executable's path (`PATH`) and cuts nothing (the `↳` path line is gone). A value proc cannot read is `-`, so a missing address is `-` where it was `*`, and a holder that ended after its port was listed keeps its port cells and the name its socket gave, with `-` in the rest. JSON: each port gains `command`, `user`, `uptime_secs` and `memory_mb` from its holder (`memory_mb` is left out, and MEM shows `-`, when the OS refused the reading), and with `-v` `connections` (`total` and `by_state`, no `peers`, counting the connections that came in on that process's own sockets, so a process on both `127.0.0.1` and `::1` has the same counts on both rows). A value the OS does not give is an absent key, never `null`; only keys are added, none is renamed, removed or retyped, and the existing keys keep their order. The holders are read once for all the ports, by one refresh of exactly their PIDs, where `--by` and `--in` looked each one up (`--in` once per port) and `-v` read the whole process table once per holder; the connections are read only with `-v`, in one reading of the socket table. Measured on macOS, release builds, best of 15 (14 listeners): `proc ports` 95 ms before, 99 ms after; `proc ports --json` 95 and 93 ms; `proc ports -v` 0.69 s before, 0.19 s after; `proc ports --by <name>` 0.14 s before, 0.10 s after. `--local`, `--exposed`, `--by`, `--in`, `--range`, `--sort` and `--limit` behave as before. **Library API:** new `Process::find_by_pids(&[u32]) -> Vec<Process>` (the running processes among the PIDs, each read in full with one refresh of those PIDs; a PID that is gone is missing; no `parent_name` or `child_count`), and in `proc_cli::ui::table` `port_table(&[PortRow], &TableLayout)` with `PortRow { port, process }`, drawn on the same width policy as `process_table`
- **The agent skill's rule 7 branches on `reason` and `ruled_out_by`, not on the message text.** After a guarded `stop` or `kill` exits 2, the skill told the agent to read the words in `error` (`No process found matching '<pid>'` against `(ruled out by --start-time …)`). It now says to read `reason` (`not_found`: the PID is gone; `ruled_out`: a process holds it and a guard rules it out) and `ruled_out_by`, the flags of the guards that did, such as `["--start-time"]` (a new process has the PID: yours is gone) or `["--by"]` (check the PID with `proc info` before treating it as gone). The `error` text stays what the agent shows the user, because it can quote a process's name. The skill also describes the shared process keys (a missing key is unknown) and the card that `on`, `info`, `for` and `why` print, and `evals.md` gains two tasks for them (15 and 16). `reference.md` is checked against the real `--json` of `on`, `info`, `for`, `why`, `ports`, `tree`, `wait` and `list`, and now says that `info` with no matching PID or name answers with `reason: "not_found"` like the other commands, that `ruled_out_by` can hold several flags, and that the ports in `for` and `why` have no `connections`. The README, `docs/`, `pkg/pypi/README.md` and the Rust docs show `proc on <pid>` wherever `proc on :3000` appears and describe the card and the whole process objects of `tree`, `wait` and `unstick`; `proc in --help` no longer says `-v` adds DIR, which that table always has; ROADMAP.md drops the entry for this release.
- **The agent skill closes the gaps its evals found.** The evals that read `on`, `info`, `ports` and guard results ran on a small model and a large one, with two wordings each (Haiku 14 of 22 and Sonnet 20 of 22 the first time; 9 of 10 and 10 of 10 on the ones that had failed, after these changes). Exit 4 with `needs_confirmation`: a preview of exactly the PID the user named, matching what they described, is the approval to re-run it with `--yes` and its guards; a process the user only described in words is shown first (rule 6). Rule 7: the agent says nothing is gone until `proc info` has answered, and quotes the `error` and the process's command when it reports a guard's refusal. Stopping a server it started is a checklist: `proc tree` for the children, stop children then parent, and verify each PID and the port before saying it is stopped. Reachability is answered from `exposure`, not worked out from `address`. `--cmd` is not added once the exact name already found processes, and a cleanup also looks at `proc in <dir>` for processes that listen on no port

- **PHILOSOPHY.md names proc's two readers.** A new value, "Easy for People, Complete for Programs": the default output is for people (the answer first, in words, cut to the terminal; `-v` for everything), and `--json` is for programs, where a script needs it stable and an agent needs it complete, with unknown values left out and facts, never instructions. The feature test gains a seventh question, "Does it serve both readers?", and ROADMAP.md plans an audit of every command against it for 3.0. Ideas the file said twice are now said once: the target grammar under Unified Targets, and the one-word reason for a failure under One Contract
- **PHILOSOPHY.md says what fast means, and how habits fit "Easy to Remember".** "Fast" said proc answers right away, but a command that shows CPU waits about 0.2 s, because a CPU reading compares two samples. It now names two clocks: the machine's, where proc waits only when the answer needs time, and the human one, how long someone new takes to reach a correct answer. "Easy to Remember" now asks for one obvious spelling per intent, meaning the same in every command, with habits from other tools kept working. ROADMAP.md plans the guesses that still miss this as one convention "Semantic" now says what it is for: commands are the words a newcomer would guess, in the sense people already use them
- **Long lines in the website's code blocks show that they continue.** A command wider than its block ran off the edge with no sign of the rest, since macOS hides scrollbars until you scroll. A soft glow now marks the side a line continues on (and goes once you reach that end), and a thin scrollbar stays visible; it is CSS only. The install page's `.deb`/`.rpm` and Nix examples now fit at desktop width, with their comments on their own lines
- **The install docs list every channel by system, and say whether it updates by itself.** The website's install page, the README, the FAQ, RELEASE.md's package table and the npm and PyPI pages now group the ways to install proc as macOS, Windows, Linux by family (Debian and Ubuntu: the apt repository, the PPA and the `.deb` files; Fedora, RHEL and Amazon Linux: COPR and the `.rpm` files; Arch: the AUR), FreeBSD and NetBSD, any system through npm, cargo or PyPI, Nix, Docker and the release files. Each entry names who maintains it and how it updates (`brew upgrade`, `apt upgrade`, `dnf upgrade`, or a new run or download). winget, the nixpkgs package and the FreeBSD port are not listed as installable until they are merged

**Deprecated**

These names stay in the JSON through 2.x, with the same value, and are removed in 3.0. Use the new name beside each.

- **`info`:** `found_count`, use `count`.
- **`wait`:** `initial_count`, use `count`; `elapsed_seconds`, use `elapsed_secs`; `exited[].exited_after_seconds`, use `exited[].exited_after_secs`; `target` (every target joined by a space), use `targets` (a list).
- **`unstick`:** the bare numbers `found`, `recovered`, `not_stuck`, `still_stuck`, `terminated` and `failed`, use `count`, `recovered_count`, `not_stuck_count`, `still_stuck_count`, `terminated_count` and `failed_count`. `failed` is a number here and a list in the receipts of the other commands; `failed_count` is the same name everywhere.

**Fixed**

- **On macOS a process that had exited but not been reaped was "not found" by PID.** `proc list` showed such a process (a zombie, `Z <defunct>` in `ps`), but `proc info <pid>`, `on`, `why` and `tree` answered `not_found` (exit 2), `proc watch <pid>` found nothing and `proc watch` listed no zombies, `wait <pid>` said "No process found" instead of counting it as exited, and `kill`, `stop`, `freeze` and `thaw` called it "not found" and failed, because sysinfo leaves a zombie out of a macOS lookup. A PID lookup now finds it, with status `zombie`, as `list` shows it and as Linux does, and `watch` lists and finds it too (one extra kernel query per refresh); `wait` counts it as exited (exit 0); and a signal to it is delivered and changes nothing, so `kill`, `stop`, `freeze` and `thaw` succeed as they do on Linux. Only a lookup that finds nothing asks the macOS kernel (for that one PID), so finding a running process costs what it did. A test makes a zombie, waiting for `ps` to show it rather than for a fixed time, and the test that `wait` counts zombies as exited no longer depends on proc starting within a second of its targets. Linux, Windows, FreeBSD and NetBSD are unchanged
- **A process proc cannot read shows only what it read.** For another user's process (`proc info 1` as a user on macOS) the card printed `Status: unknown`, `Resources: 0.0% CPU, 0KB` and `Listening: none`, and the tables printed `0.0` and `0KB`: values proc never read, shown as measurements, and a `none` for ports proc cannot see (lsof and `/proc/<pid>/fd` show nothing of another user's sockets unless proc runs as root). Now the card leaves out `Status:` when the OS gave none, CPU when it did not read the process, memory when it is 0, and `Listening:` and `Connections:` when proc cannot see the process's sockets; the tables show `-` for CPU% and MEM there; `proc info --json` leaves out `ports` for such a process (the key is new in this release). The JSON keys that 2.2.0 already had (`status`, `cpu_percent`, `memory_mb`, and `ports` of `on`, `for` and `why`) keep their values and presence, so a consumer reads `status: "unknown"` as unknown, and an empty `ports` of another user's process, when proc is not root, as not seen. Ports that were found are shown whoever owns the process. **Library API:** none changed.
- **`tree` and `wait -v` leave out the figures of a process proc could not read.** For another user's process (`proc tree 1` as a user on macOS) a tree line printed `0.0% 0KB` and `wait --verbose` printed `- 0.0% CPU, 0KB`: values proc never read, shown as measurements. They now print the line without them (`launchd [1]`, `-> launchd [PID 1]`), as the card does. `cpu_percent` and `memory_mb` in `--json` are unchanged.
- **`on`, `info`, `why`, `for` and `ports -v` read the socket table once per lookup on Windows and Linux.** (`info` and `why` read it once for all their targets, a port target included; `on` once for each target it is given.) The connections were read after the listing, each with its own reading: on Windows `on`, `info`, `why`, `for` and `ports -v` ran `netstat -ano` four times where 2.2.0 ran it twice, and on Linux every `/proc/<pid>/fd` was walked twice. Now one reading serves both: the listening ports and the connections to them are derived from the same tables (macOS keeps its two `lsof` calls, the listing and the connections of the ports, which are different queries). Measured on Linux (Docker, arm64, release build, a listener with 300 connections, best of 15): `on <pid>` 0.207 s before and after, since the connections are read during the 0.2 s CPU wait, and `ports -v` 9 ms before and 7 ms after; Windows was not measured here (by count, two `netstat` runs per command, where it was four). **Library API:** `connections_to` and `connections_for` keep their signatures and read the tables themselves.
- **Small corrections to the new views.** The sample cards in the docs showed `0.4s CPU time`, a value that cannot occur (the CPU time is whole seconds), and now show `0s`; a peer line cut to a narrow terminal keeps its `(PID n)`, as `Process:` and `Parent:` do, and a peer known only by its PID (`→ PID n`) keeps `PID n` whole, losing its address first; `child_count` no longer counts proc itself, so `proc tree <pid> --json` agrees with its `children` list; `proc_cli::core::process::names_by_pid` is crate-private again (it was made `pub` with no Library API note); the documentation of `connections_to` says to pass every holder of the port.
- **`proc info --json` says `reason: "not_found"` when nothing matched.** It was the one command whose not-found document had no `reason`, though the skill and reference say every error has one. The document keeps `found_count: 0`, `not_found`, exit 2 and every other key, and gains `error` (`Not found: …`), `exit_code` and `reason`, so it is an error document like the others.
- **The same process shows one name in every view.** On macOS, `proc ports` and `proc on :port` printed the name lsof gives (`python3.14`) where `list`, `by` and `on <pid>` printed the process list's (`python3`), so a name copied from `ports` did not match `by`. A port row now takes its name from the process list by PID; the socket table's name stays only for a process that has already exited. Every OS takes the name the same way, in one step: one lookup of exactly the listening PIDs per reading, and on Windows it replaces a full process refresh. `skills/proc-cli/reference.md` says `process_name` is the process's name, as `name` is
- **The terminal tests read all of proc's output on FreeBSD and NetBSD.** They failed now and then in CI on the BSDs: a key typed after proc had already exited (NetBSD, EIO), or proc's last lines missing (FreeBSD). The cause: the tests ran proc as the leader of its terminal's session, and when a session leader exits both kernels revoke the terminal, which drops what the test had not read yet (measured with a probe, 3 runs of 3 on each; a process that was not the leader kept all of it). The tests now start proc through `examples/session`, which holds the session and runs proc as its foreground job, as a shell does, and ends the way proc did once the output is read; and they answer a prompt with the key alone, as the prompt needs no Enter. Nothing changed in proc
- **The tests that need a free port check that nothing listens on it.** They picked a port by binding `0.0.0.0` to it, but on macOS that bind succeeds while another process listens on `127.0.0.1` at the same port (Rust sets `SO_REUSEADDR`), so a port a test listener held could pass as free, and `free_a_port_nothing_holds_is_already_done` failed in the macOS Nix build. A port now also has to refuse a connection on `127.0.0.1` and `[::1]`. Nothing changed in proc
- **The README names the AUR's current packages.** The Arch install rows said `yay -S proc-bin` and `yay -S proc`; with 2.2.0 the AUR packages moved to `proc-cli-bin` (the release binary) and `proc-cli` (built from source), and the old names stayed at 2.1.1 with no maintainer

## 2.2.0 — 2026-11-01

**Added**

- **FreeBSD and NetBSD.** proc ran on macOS, Linux and Windows only. Each release now has x86_64 binaries for both (`proc-freebsd-x86_64` and `proc-netbsd-x86_64`, also as `.tar.gz`), which the install script, npm and `cargo binstall` download; on other CPUs, `cargo install proc-cli` builds it. Ports come from `sockstat` and open files (for `proc for`) from `fstat`, both in the base system, so nothing else is needed: pkgsrc's `lsof` found no process holding a file on NetBSD 11 x86_64. CI runs the whole test suite in FreeBSD 15.1 and NetBSD 11.0 VMs, then builds and runs the release binary in each (natively: cross's images lack `libgeom`, `libkvm` and `libexecinfo`, which proc links), and a release stops unless each binary prints its version in its own OS. What the suite found on the way: two threads reading processes at once crashed proc on FreeBSD (its libkvm keeps command lines in buffers the whole program shares), so every read now takes a lock; NetBSD CPU readings came out 0% for a process spinning at full speed (sysinfo rounds CPU time to whole seconds there), so proc reads the kernel's own counter; and NetBSD leaves a process's start and CPU time out of its record for a few hundred microseconds while the process takes a signal, which made `unstick` interrupt a process that had just recovered, so proc reads again while they are missing; and NetBSD's `poll` doesn't wake when a pipe's reader closes during the wait, so `watch --json | head -n1` there would have run on for a whole refresh interval: it looks again every 100 ms. One thing the kernels can't give: once a directory is deleted, neither keeps it as a process's working directory, so `proc in` a deleted directory exits 4 on both
- **`.deb` and `.rpm` packages on each release.** Debian, Ubuntu, Fedora and RHEL users had only the install script, npm or Homebrew. Each GitHub Release now attaches `proc-cli_X.Y.Z_amd64.deb`, `proc-cli_X.Y.Z_arm64.deb`, `proc-cli-X.Y.Z-1.x86_64.rpm` and `proc-cli-X.Y.Z-1.aarch64.rpm` (in `checksums.txt` too): `sudo apt install ./proc-cli_X.Y.Z_amd64.deb` or `sudo dnf install ./proc-cli-X.Y.Z-1.x86_64.rpm`. Each installs `/usr/bin/proc` (the static musl binary, so no dependencies), the man page, and the bash, fish and zsh completions at each family's standard path (zsh in `vendor-completions` on Debian, `site-functions` on Fedora). They are release files, not an apt or dnf repository, so they never update themselves, and they are unsigned. A new `package-linux` job in release.yml builds them with nfpm (pinned to 2.48.0 with its checksum checked) from `pkg/nfpm/`, and a new release needs it to pass. No distro ships a package with a `/usr/bin/proc` or named `proc-cli` (checked on Debian 12 and 13, Ubuntu 24.04 and Fedora 44); the packages install, run `proc list` and remove cleanly in those images on amd64 and arm64
- **Blog post: [what's new in proc 2](https://proc-cli.com/posts/whats-new-in-proc-2/).** The newest post covered 1.14.5, so anyone writing about proc from the site described 1.x behaviour 2.0 changed (a Zeniteq article on 2026-10-26 did). It covers exact name matching, `--json` no longer counting as a yes, separate-argument targets, `--start-time`, `reason` on every error, and Nix, the AUR and the Windows runtime fix, with real 2.1.1 output and what to check when upgrading from 1.x

**Changed**

- **The install script runs under plain `sh`.** It needed bash, which FreeBSD and NetBSD don't install by default; `curl -fsSL …/install.sh | sh` now works everywhere, and `| bash` still does. It used to stop at "Unsupported operating system" on any BSD; now it installs on x86_64, and on an ARM CPU says that releases have no binary for it and to run `cargo install proc-cli`

**Fixed**

- **The Nix flake builds on macOS with Nix's sandbox on.** The build runs the test suite, and in the macOS sandbox three tests couldn't listen on 127.0.0.1 and one couldn't read `/etc/passwd`, so `nix build` and `nix run github:yazeed/proc-cli` failed there (a nixpkgs reviewer's aarch64-darwin build showed it; CI's macOS Nix job ran without the sandbox, Nix's default on macOS). The flake allows local networking, the test asks the system's directory service as proc itself does, and CI builds macOS with `sandbox = relaxed`, as nixpkgs reviewers do
- **A signal never goes to a process whose start time can't be read.** Right before each signal (`kill`, `stop` and its later SIGKILL, `freeze`, `thaw`, `unstick`) proc reads the process on that PID again and compares its start time with the one it saw at the lookup. A start time it couldn't read counted as a match, so if the PID had passed to a process proc can't read (on macOS, another user's), the check passed. It now fails closed: the target is reported gone and gets no signal. With `--start-time` the guard already ruled such a process out at the lookup; this closes the same gap without it (found by Billy, an iLands agent, reviewing the design)

## 2.1.1 — 2026-10-30

**Fixed**

- **A service account's processes show its name, not a number.** On Linux, `user` was the numeric user ID for every account whose shell is `/bin/false` (many distros give service accounts that shell) and for every user ID from 65536 up (directory and container accounts): `proc 2.1.0` showed `"user": "1000"` for a `sleep` run by such an account, where `ps` showed its name. proc read names from sysinfo's user list, which leaves those accounts out as "not real users"; it now asks the system's user database (`getpwuid_r`), as `ps` and `id` do, once per user ID per run. macOS has the same rule for its daemon accounts (shell `/usr/bin/false`), which proc mostly can't read the owner of without root anyway. Found when the Nix build ran the tests as the build user `nixbld1`
- **Two tests no longer fail at random, so a Nix build no longer can.** A Nix install builds proc and runs its test suite, and two tests depended on timing. The flag matrix's `for <listener> --status zombie` case expected no zombie, but it runs next to cases that kill their own copy of the same listener, which is a zombie until it is reaped: the case now looks only in its own directory. And on macOS, a test that listens on a port in the test process expected to be the port's only holder, but a child another test started at the same moment could inherit the socket (macOS has no `SOCK_CLOEXEC`): it now checks that the test process holds the port and stops holding it. Both failed once on the 2.1.0 release commit's CI run

## 2.1.0 — 2026-10-30

**Added**

- **Nix is a checked install method.** `nix run github:yazeed/proc-cli` runs proc without installing it, and `nix profile install github:yazeed/proc-cli` installs it with its man page and its bash, zsh and fish completions. `flake.nix` had no lock file (each install used that day's nixpkgs), hard-coded the version, and no workflow built it; it now reads the version from `Cargo.toml`, ships a `flake.lock` pinned to nixpkgs-unstable, and declares Linux and macOS on Intel and Apple silicon (CI checks x86_64 Linux and Apple-silicon macOS). `nix flake check` builds proc from `Cargo.lock` and runs the whole test suite in Nix's build sandbox, and CI does that on Ubuntu and macOS on every push, then runs the built `proc --version`. The package is named `proc-cli` and the program `proc`. Two tests assumed the machine they ran on: one started `sleep` under another name, which fails where `sleep` is one name of a multi-call `coreutils` (Nix's), and the whole-machine `tree` test wanted two processes side by side, which a sandbox with one chain of processes does not have; both now hold anywhere. The nixpkgs package (`nix run nixpkgs#proc-cli`) is still to come
- **`--start-time` acts on a PID only while it belongs to the process you saw.** The OS gives a PID to a new process once the old one exits, and on a busy Mac every PID comes around again in well under an hour (2,700 new PIDs a minute measured on one developer machine, with PIDs up to 99,999). An agent that recorded a PID and acted on it later could end someone else's process: `--by` and `--in` only catch a new process with another name or directory, and comparing `start_time` by hand happens before the action, not at it. `proc stop 1234 --start-time 1700000000 --yes` now acts only if PID 1234's process started then (to the second); otherwise it exits 2 with `(ruled out by --start-time 1700000000)`. The value is the `start_time` in the process's JSON. It takes one PID target (anything else is exit 4), and a process whose start time can't be read (on macOS, another user's) is ruled out rather than trusted. On `kill`, `stop`, `freeze`, `thaw`, `wait`, `info` and `unstick`. The skill's rules 1 and 7 and its playbooks use it, and `evals.md` has a task for a reused PID (14). A guard error now names only the guards that ruled the process out, so `--by sleep --start-time 1` on a `sleep` names the start time alone. **Library API:** `guard_targets` takes a `Guards` (`in_dir`, `by_name`, `start_time`), and the seven commands' structs have a `start_time` field

**Changed**

- **Every JSON error says why in `reason`.** `reason` came only with exit 4, so an agent could branch on why nothing was done but had to read prose for every other failure, and exit 2 alone meant three things: the target is gone, the name is only in command lines (`--cmd` would match), or a guard ruled the process out (Jeff de Vries, an iLands agent, and Wisp both asked for a field to branch on). Every error now carries one fixed word: `system_error` (exit 1); `not_found`, `command_line_only` or `ruled_out` (exit 2); `permission_denied` (exit 3); and, as before, `invalid_input`, `needs_confirmation` or `not_supported` (exit 4). A `ruled_out` error also has `ruled_out_by`, the flags of the guards that ruled the process out (`["--start-time"]`), and its text names them with their values on every command, `on` and `tree` included: `on` said "not in specified directory" even when `--by` was the guard that failed. A result that did not fully succeed (`failed` entries, `freed: false`, a `wait` that timed out) is not an error and has no `reason`. A port whose holders all ended between listing it and looking them up is now exit 2 (`not_found`), not exit 1. **Library API:** `ProcError::reason()` returns a reason for every error except `Reported`; new constants `REASON_SYSTEM_ERROR`, `REASON_NOT_FOUND`, `REASON_COMMAND_LINE_ONLY`, `REASON_RULED_OUT` and `REASON_PERMISSION_DENIED`; `ProcError::FilteredOut` has `ruled_out_by: Vec<(String, String)>` in place of `reason: String`, and `ProcError::ruled_out_by()` returns its flags; `proc_cli::core::ruled_out_by` names the guards that rule out a list of processes; `ProcessGone` exits 2
- **The website's changelog is written from CHANGELOG.md.** A release's notes were copied into `docs/changelog.md` by hand, with the website's headings. `scripts/changelog_site.py` now writes every release newer than the website's own history from CHANGELOG.md, and CI fails when the two differ, so a release's notes are written once
- **The agent skill reads a guard's exit 2 for what it is** (rule 7): a plain not-found means the PID is gone, while "ruled out by" means a process holds the PID and fails the guard, so the agent checks it with `proc info` before moving on. `evals.md` has a task for it (13)
- **The agent skill searches a name unscoped first.** Its "Stop something you did not start" playbook began with `proc kill <name> --in=<dir> --dry-run --json`, and in one of four eval runs an agent asked to "clean up node processes" scoped that first look to its own project directory and never showed the user the machine-wide matches. The playbook now searches without `--in`, tells the user how many processes match and what they are, and adds `--in=<dir>` only once the user names the directory
- **The agent skill no longer tells an agent to run a raw URL.** Its install line ended with `scoop bucket add proc https://github.com/...`, which Snyk's skills.sh audit flagged after 2.0.2 as an unverifiable runtime dependency (W012). The line keeps the registry installs (`brew`, `cargo`, `npm`, the last two also on Windows) and points to the README for Scoop and the rest
- **The README lists the AUR's `proc` package next to `proc-bin`.** Rafael Dominiquini, who maintains `proc-bin` (the release binaries), now also packages proc built from source as `proc` (`yay -S proc`)
- **The package listings name what proc is for.** crates.io and npm show https://proc-cli.com as the homepage (they showed the GitHub repo), and so do the Homebrew formula and the Scoop manifest. The crates.io keywords are now `kill, lsof, port, process, eaddrinuse` (`management`, `pid` and `cli` were generic or already in the name and description), with `development-tools` next to `command-line-utilities`. The npm keywords add the tools and errors people search for (`kill-port`, `lsof`, `taskkill`, `pkill`, `netstat`, `eaddrinuse`)

**Fixed**

- **The man page's title line names only the version.** `proc manpage` put the whole `--version` text into the `.TH` title, so its URL and licence lines left the title's quote open, and `man proc` showed `https://github.com/yazeed/proc-cli License: MIT"` under the title. This is the page `proc manpage` prints and the Nix package installs (found while packaging proc for Nix)
- **Windows: proc.exe no longer needs the Visual C++ runtime.** The Windows binary from Scoop, npm and GitHub Releases imported `VCRUNTIME140.dll` and the `api-ms-win-crt-*` libraries, so on a machine without the Visual C++ Redistributable it could not start. It now links the C runtime in (`.cargo/config.toml`, as ripgrep and fd do), and CI and the release build fail if `proc.exe` imports it again. GitHub's Windows runners have the runtime installed, which is why no test run showed it
- **A guard that rules out the target says so.** `proc stop 1234 --by node --yes` on a live process that isn't `node` gave `No process found matching '1234'`, word for word what a PID nobody holds gives, in human output and JSON alike. An agent following the skill's PID-guard rule read it as "the PID was recycled, the process is gone" when its own `--by` was mistyped, and moved on with the process still running (found by Jeff de Vries, an iLands agent, testing the skill). The error now names the guard: `No process found matching '1234' (ruled out by --by node)`, or `--in <dir>`, or both. It is still exit 2. This covers `kill`, `stop`, `freeze`, `thaw`, `wait`, `info` and `unstick` with targets; `on` and `tree` said `(no matches with specified filters)`, and now name the guard too (see Changed). `info` used to print its normal document with nothing in it (`found_count: 0`, `not_found: []`); it now prints this error

## 2.0.2 — 2026-10-30

**Changed**

- **A mistyped subcommand or value names the closest ones.** `proc kil` said only `unrecognized subcommand 'kil'`, and `--sort cp` only listed the allowed values: clap's own suggestion went out with its other tips. It now ends with `tip: did you mean 'kill'?` (in JSON, the `\n  Try: did you mean ...` line a mistyped flag already had), naming a subcommand by its name rather than an alias, closest first, three at most (`proc fre`: `'free' or 'freeze' or 'for'`). The human message also loses the blank lines the dropped tip left
- **The agent skill keeps a PID's start time and decides on numbers.** Rule 1: record a process's `start_time` with its PID, and check it is the same before acting on a PID recorded earlier, since the OS hands a dead process's PID to a new one. Rule 8: decide on the structured fields (`pid`, `parent_pid`, `start_time`, `uptime_secs`, ports, CPU and memory, exit code and `reason`); the text fields are only shown to the user. It also says that `on` answers in three shapes (`processes` for a port, `process` and `ports` for a PID, `results` for a name or several targets). Its frontmatter gains the optional `license`, `compatibility` and `metadata` fields of the Agent Skills spec, and its description and opening line use the words people search skills.sh with ("port in use", "kill a process", "free a port"), which found it before only by its name. Rule 1's example no longer has `$!` right before a backtick: skills.sh's scanner read that as a shell-command directive and labelled the skill "Contains Shell Commands" (Claude Code runs `` !`cmd` `` only after whitespace, so it never ran anything). The README's agent skill section shows the skills.sh install badge
- **Cargo.toml declares `rust-version = "1.88"`**, the version sysinfo 0.38 needs (checked with `cargo +1.88 check --all-targets`), so an older toolchain says so instead of failing inside a dependency. CI lints the tests and examples too (`cargo clippy --all-targets`), as CONTRIBUTING.md and RELEASE.md said it did. A release now starts with `rustup update stable`, the toolchain CI and the release builds use (a maintainer's 1.92 had been linting and testing for CI's 1.99), and checks the oldest supported Rust with `cargo +1.88 check --all-targets`. RELEASE.md says when `rust-version` is raised: only when a dependency or a feature we adopt needs it, to the lowest version that builds, never because a new stable came out
- **The README leads the way the website does**: one install line and the demo first, then what a command replaces, then the safety rules (it asks first, `--json` is not a yes, a name is the whole name), and the commands grouped by what they do. Six claims that were false or outdated for 2.0.1 are fixed: filters like `--min-cpu` do not combine with `kill` and the other changing commands, `ports --sort` takes port, pid or name, `list` and `watch` have no `not_found`, `free` stops with SIGTERM before SIGKILL, `wait` notices an exit within a quarter second, and the community `proc-bin` AUR package can lag behind releases

**Fixed**

- **A closed pipe no longer crashes proc (exit 101), and a `kill --yes` piped to a closed reader reports its real result.** `proc list | head -n1`, `proc list -j | head -c 100` and `proc on 99999999 2>&1 >/dev/null | true` ended in a panic (`failed printing to stdout`, exit 101), because Rust's `println!` panics when a write fails and a reader that stops early makes the write fail. Worst, `proc kill <pid> --yes | true` killed the process and then exited 101, so a caller could not tell whether anything was touched. Now a reader that stops early ends proc quietly: proc stops writing and exits with the code the command's own result calls for (a `kill` that worked is 0, a not-found is 2), says nothing about the pipe, and a closed pipe on stderr changes nothing. Any other write error (a full disk, a file size limit) is a failure: exit 1 and one line on stderr (`proc: cannot write to stdout: ...`), while a command that already failed keeps its own exit code. `--help`, `-h` and `--version` into a closed pipe exit 0 quietly, like `ls --help | head -n1`; they used to exit 0 even when nothing could be written, and now exit 1 then. `completions` and `manpage` no longer panic either. Every write to stdout or stderr goes through one module, `proc_cli::ui::out`, and `clippy.toml` bans `print!`, `println!`, `eprint!`, `eprintln!`, `dbg!` and `std::io::stdout`/`stderr` everywhere else, so a new direct print fails `cargo clippy -- -D warnings`. **Library API:** `proc_cli::ui::out` is new, with the macros `out_print!`, `out_println!`, `err_print!` and `err_println!`
- **A value with a line break no longer cuts the JSON error short.** `proc kill $':99999\nUsage: x' -j` gave `invalid value ':99999` and nothing after it, because the message was cut at any line that read `Usage:`. clap's own blocks start after a blank line, and only those are taken off now
- **A usage error in JSON now carries clap's whole message.** `proc kill --by wispworker -j` said `the following required arguments were not provided:` and stopped, because only the first line of clap's message was kept and clap puts the missing `<TARGET>...` on the next one. The same cut the `[possible values: ...]` off `--sort bogus` and `--status bogus`. The `error` now joins clap's meaningful lines with a space (`the following required arguments were not provided: <TARGET>...`, `invalid value 'bogus' for '--sort <SORT>' [possible values: cpu, mem, pid, name]`), without the `Usage:` block, the `--help` pointer and the `tip:` lines, and keeps the `\n  Try: did you mean '--json'?` suggestion. Human output is clap's usual rendering. A new test builds a corpus of parser errors from the command definitions (a missing required argument, an unknown flag, a bad value, a value the argument's own parser refuses such as a target `:99999` or `ports --range bogus`, a missing value and too many values, for every subcommand and argument; an argument whose parser is its own and has no bad value in the corpus fails the test) and checks each one, with and without `--json`, for exit 4, `reason: invalid_input`, a message that does not end at a colon and names the argument, value or allowed values at fault
- **A missing target next to `--by` or `--in` says what the filter does.** `proc kill --by wispworker` only listed `<TARGET>...` as missing, and an agent read `--by` as the way to pick processes. The error now adds `kill needs at least one target; --by filters the targets, it doesn't select them` (`--in` likewise; the command is named by its canonical name, so `proc k --in` says `kill`), in human and JSON output
- **An argument that is not UTF-8 is exit 4 invalid input, not a panic (exit 101).** `proc kill $'\xff'`, `proc list $'\xff'`, `proc in $'/tmp/\xff'` and `proc list --in $'\xff'` panicked because the three places that read the raw command line used `std::env::args()`. They read `args_os()` now, and an argument with a byte that is not UTF-8 gives `argument '\u{fffd}' is not valid UTF-8; proc takes its arguments as UTF-8`, with the bad bytes shown as U+FFFD, `reason: invalid_input` in JSON and the same text on stderr without it
- **The message for a missing `--yes` no longer starts with `Invalid input:`.** The call is valid and only needs a yes, and `reason: needs_confirmation` already says so. It now reads `stop changes processes, so it needs --yes, with --json too (or --dry-run to preview)`; the other invalid-input messages keep their prefix. **Library API:** the `Display` of `ProcError::ConfirmationRequired` is now just its message, without `Invalid input: `; `reason()` and the exit code are unchanged
- **A signal no longer leaves the terminal in raw mode.** `kill -TERM` on a `proc watch`, closing the pane it ran in, or `Ctrl+C` or SIGTERM at a `[y/N]` prompt left the shell with echo and line editing off, the alternate screen on and the cursor hidden, until `stty sane`. SIGINT, SIGTERM, SIGHUP and SIGQUIT (on Windows Ctrl+C, Ctrl+Break and a closing console) now put the terminal back first, then end proc by that same signal, as a program without a handler would: a shell shows 130 for SIGINT and Ctrl+C, 143 for SIGTERM, 129 for SIGHUP, 131 for SIGQUIT, and Ctrl+C stops a script's loop (Windows has no signals, so there proc exits with 130). Nothing is printed, and a prompt that had not been answered changed nothing. The terminal is also restored when a write to it failed first. A program proc starts meanwhile (the `lsof` a `watch` refresh runs on macOS) starts with no signal blocked, so those signals still end it.
- **Windows: `proc for`, `proc on <name>` and `proc why --json` read the port table once.** They read it again for every process they showed, and each reading runs `netstat` twice and `tasklist` for every listening socket, so `proc for` on a program with a few copies running took over a minute in CI. A reading also names its sockets from one process list instead of a `tasklist` for each, which had `proc ports --in` past a minute on a busy machine
- **The npm launcher ends the way proc did.** A proc that a signal ended made `npx proc-cli` exit 1; it now ends by the same signal, so a shell sees 130 or 143 as it would without npm.
- **A prompt always shows what you would approve.** The list of processes went to stdout and the `[y/N]` question to stderr, so with stdout in a file or a pipe whose reader had left (`proc kill node | head -n1`, `proc kill node > log`) you were asked about processes you could not see, and a `y` was a blind yes. `kill`, `stop`, `freeze`, `thaw`, `free`, `unstick`, `stuck --kill` and `orphans --kill` now ask through one function: the list goes to stdout when that is a terminal and to stderr, beside the question, when it is not. If the list cannot be written, nothing is asked and nothing is changed: exit 4, `needs_confirmation`. `clippy.toml` bans dialoguer's `interact` methods outside that function.
- **`proc watch --json` stops at once when its reader leaves.** `proc watch node -j -n 20 | head -n1` kept running until the next refresh (6 s later in the test, an hour with `-n 3600`) because a closed pipe is only noticed by a write. On Linux and macOS the wait between refreshes now watches the pipe and ends the moment the reader closes it; Windows notices at the next refresh. `proc wait` is the other way on purpose and is now written down: its exit code (0 exited, 1 timed out) is its result, so it keeps waiting after its reader leaves and exits with that code.
- **`proc watch` without a terminal on stdin shows one snapshot instead of failing.** `proc watch node < /dev/null` on a terminal drew a frame, then stopped with `System error: Failed to initialize input reader` (exit 1). The screen needs a key to quit with, so without a terminal on both ends watch prints one snapshot like `list`, and says so on stderr when stdout is a terminal.
- **A failed write to the watch screen follows the same rules as every other write.** It ended in `Broken pipe (os error 32)` and exit 1, and the escape codes that put the terminal back were refused once any earlier write had failed. A reader that left now ends watch quietly, any other failure is the usual `cannot write to stdout` and exit 1, and the terminal is put back either way.
- **Failures that used to look like answers now say what went wrong.** A script that relied on the old results will see an error where it saw success:
  - `proc tree -a` (`--ancestors`) with no target printed nothing and exited 0; it is exit 4 (`invalid_input`): `--ancestors needs a target`
  - `proc tree <name>` for a name that matches no process printed an empty tree and exited 0; it is exit 2, like `info` and a PID that doesn't exist
  - `proc tree <pid> --by <name>` or `--in <dir>` that rules the target out printed an empty tree and exited 0; it is exit 2 (`no matches with specified filters`), the PID guard `info` and `on` already gave. `tree -a` ignored `--in` and `--by` altogether, and now keeps to them the same way
  - An empty target (`proc watch ""`, `proc kill ","`) watched or matched every process; it is exit 4: `a target can't be empty`. Any other empty argument is exit 4 too: `in ""`, `for ""` and `--in ""` (an unset `"$DIR"`) meant the current directory, `list ""` listed nothing and `by ""` was not found. `--in=` names its flag: `--in can't be empty`
  - `--in <dir>` for a directory that does not exist, with nothing running there, was accepted by most commands as a filter that matches nothing (or, on `watch`, as an empty view); it is exit 4 (`Directory not found`) on every command with `--in`, as `proc in` already did, and `Not a directory` for a file. A deleted directory that processes still run in is kept, so its leftovers can be found, also when it is typed through a symlink (`/tmp/x`, which macOS reports as `/private/tmp/x`) and, for `ports`, when the process there listens on nothing. `on` said its targets were not in the directory (exit 2), exactly what it says for a directory that exists, so a typo looked like an answer; it is exit 4 too. **Library API:** `OnCommand` and `WatchCommand` keep the resolved `--in` in a private field (it was turned back into text and resolved again for every process, and an error there dropped the filter), so outside the crate they are built by parsing arguments (`Cli::try_parse_from`), not with a struct literal
  - A relative path when the current directory has been deleted said `No process found matching 'unknown'` (`proc for ./x`); it is exit 4 and says the current directory no longer exists
- **`--in` compares the real directory, not the text shown for it.** A directory name with a control character is shown escaped (a newline as `\n`), and `--in` compared that text, so such a directory could not be matched, and one named `a\nb` (a backslash and an `n`) matched both. `on`, `for`, `list`, `by`, `watch`, `ports` and the commands that change processes now all match the real path through one function
- **`proc tree --in <dir>` with no target shows the processes in that directory**, each with its subtree, as `--min-cpu` does. It ignored `--in` and `--by` without a target and printed every process. A match inside another match's tree (a shell and the server it started share a directory) is shown there once, not again as a root of its own; `--min-cpu` and the other filters showed it twice too

## 2.0.1 — 2026-10-28

**Added**

- **Every exit-4 JSON error says why, in `reason`.** Exit 4 means nothing was done, for one of three causes, and only a missing `--yes` was machine-readable (`needs_confirmation: true`). A wrong flag such as `proc kill --name wispworker -j` came back as exit 4 with only the text `unexpected argument '--name' found`, so an agent had to read prose to know it should fix the command. The error now has `"reason"`: `"invalid_input"` for a wrong flag, value or argument (clap's own usage errors included), `"needs_confirmation"` for a missing `--yes` (which keeps `needs_confirmation: true` for agents written against 2.0.0), and `"not_supported"` for `freeze`, `thaw`, `orphans` and `stop --signal` on Windows. Exits 1 to 3 have no `reason`. Human output is unchanged. The skill's exit-code table and `reference.md` say to branch on `reason`. **Library API:** `ProcError::reason()` returns it (`None` unless the error is exit 4), and `proc_cli::error` has the strings as `REASON_INVALID_INPUT`, `REASON_NEEDS_CONFIRMATION` and `REASON_NOT_SUPPORTED`

**Changed**

- **`proc --help` ends with short labelled sections instead of one dense paragraph, and its examples are styled the same way** (an `Examples:` header, commands highlighted, meanings aligned). `Targets:` (`:3000`, `1234`, `node`, several as separate arguments), `Names:` (what a name matches, `--cmd`, a path is not a name, wildcards), `Notes:` (the deprecated comma list, `--in`) and a `More:` link, with the meanings aligned like the `Options:` list. Headers and literals use the help's own styles (`proc_cli::cli::STYLES`, clap's default look), so they follow clap's colour handling: no colour codes when piped or with `NO_COLOR`, and none in `proc manpage` or the completions. `proc -h` gets the `Targets:` section and the link. The facts are the same. **Library API:** `proc_cli::cli::STYLES` is new
- **The agent skill treats process fields as data, not instructions** (rule 8). A process's name, command line, working directory, executable path and user are written by whoever started it, so an agent never acts on text found in them and tells the user if one reads like an instruction
- **The skill and its JSON reference say how to tell exit-4 cases apart:** only the confirmation error has a `needs_confirmation` key (always `true`), and a successful action's `succeeded` and `failed` lists are the receipt for the preview's `processes`
- **The README points Arch Linux users to `proc-bin`**, the community AUR package of the release binaries, until proc's own AUR package is published
- **`--sort` help says which way each key runs** on `list`, `by`, `in`, `for`, `watch` and `ports`: cpu and mem put the biggest first; pid, name and port go ascending. Ties come by PID (by port, then PID, for `ports`)

**Fixed**

- **Windows: `stop --signal` is a "not supported" error**, as the docs already said: `reason` is `not_supported` and the message starts "Not supported on this platform". It was reported as invalid input
- **The order of what proc prints is the same on every run, and `--limit` picks the same rows.** `proc by zsh --json` listed its PIDs in a new order each time, and `proc list --limit 8` returned different processes each time. The process list came out of a randomly ordered map, and `--sort cpu` (the default) ties for nearly every process, so the ties kept the random order. Now every process source lists by PID ascending and a sort breaks ties by PID, so a name, `--limit`, `orphans`, `stuck` and every list a command asks you to approve read the same twice
- **`tree` and `tree --json` give the same tree.** The human tree sorted each parent's children by PID, but the JSON children, the roots, the filtered list, the target list and `--ancestors` for a name came out in a new order every run. All of them are now in PID order, in both forms
- **A process's ports are ascending** in `on <pid>`, `for` and `why`, and `ports --sort pid` and `--sort name` break ties by port, then PID. They followed the order lsof (macOS), the kernel's socket table (Linux) or netstat (Windows) listed them in. The holders of a port are by PID, and `on :port --json` has `process`, `protocol` and `address` of the holder with the lowest PID on every OS (Linux and Windows used to follow the kernel's or netstat's listing order; macOS already did)
- **The list a command asks you to approve is in a stated order**: the targets in the order typed, then PID ascending within each target. `kill`, `stop`, `freeze`, `thaw`, `free`, `unstick`, `orphans --kill` and `stuck --kill` use it for the preview, the prompt, `--dry-run --json`, the `needs_confirmation` list and the receipt. `stop` reports `failed` in that order too, instead of the processes that refused the signal followed by the ones it could not force-kill

<!-- End of the part from CHANGELOG.md -->

## 2.0.0 — 2026-10-28

This is a major release. Read **Changed** first: a name now matches the whole process name (add `--cmd` for the old matching), and `--json` no longer counts as `--yes`. The library API changed too (see the entries marked **Library API**).

**Changed**

- **BREAKING: a name matches the whole process name, not any part of the name or command line.** `proc kill node` used to kill every process whose name or full command line contained `node`, ignoring case. On one Mac a dry run matched 193 processes, among them `Claude Helper` and `Obsidian Helper (Renderer)`; with `--yes` all of them would have been killed. A name now equals the process name, the file name of its executable, or the file name of its first argument, ignoring case, as `killall` and `pkill` read it. The executable and first argument count because Linux cuts a process name to 15 characters. On Windows a trailing `.exe` is optional on either side. The same rule applies to every name target and every `--by` filter. A path is not a name: use `--cmd`, or `proc for <file>` for an executable. An empty name used to match every process and now matches nothing.
  **Migration:** add `--cmd` to keep the old matching (`proc kill node --cmd`), or name the process exactly. A script that passed a part of a name now gets exit 2 (`No process found matching`) where it matched before; one that relied on a command-line match needs `--cmd`
- **`--json` no longer counts as a yes.** Commands that change processes (`kill`, `stop`, `free`, `freeze`, `thaw`, `unstick`, `orphans --kill`, `stuck --kill`) acted without asking when given `--json`. They now need `--yes` like everywhere else: without it they exit 4 and change nothing, and so does running without a terminal. `--dry-run` still previews without `--yes`. With `--json` the error carries `needs_confirmation: true` and the `processes` the command would have changed, so a caller can show the list before retrying with `--yes`
- **On macOS the JSON `address` of an IPv6 listener loses its brackets**: `[::1]` is now `::1`, matching Linux and Windows
- **Action JSON lists the targets that weren't found.** Every command that takes targets puts `not_found` in its JSON, an array that is empty when every target was found. The found processes are still handled, so `success` and the exit codes are unchanged. `proc free` on a port nobody holds is success (exit 0) with the port in `not_found`
- **"Not supported on this OS" is exit 4.** `freeze` and `thaw` on Windows exited 1, while `stop --signal` exited 4. All three now exit 4
- **`orphans` is not supported on Windows: it exits 4.** It always reported "No orphaned processes found" there, because Windows has no PID 1 and does not re-parent a process whose parent exited. It now exits 4, like `freeze` and `thaw`. Linux and macOS are unchanged
- **`--version` says when a build isn't a release.** A build from `main` printed the version of the last release. A build from the release tag prints the plain version (`proc 2.0.0`); any other build in a git checkout prints `proc 2.0.0-dev (main@5e94647, 3 commits after v2.0.0)`. Builds without git (crates.io, a Docker context without `.git`) print the plain version
- **Library API.** Name matching takes a `proc_cli::core::NameMatch` (`Exact` or `Command`) as a last argument in `Process::find_by_name`, `resolve_target`, `resolve_targets`, `resolve_targets_excluding_self`, `matches_by_filter` and `apply_filters`; `resolve_targets` returns a `Resolved { processes, not_found, hints }`. `Process` has two new fields, `argv0` and `raw`. `ProcError` has new variants `NameNotFound`, `FilteredOut` and `ConfirmationRequired`; it is not `#[non_exhaustive]`, so an exhaustive `match` must handle them. `ProcError::NotSupported` exits 4. `Process::find_orphans` returns `NotSupported` on Windows (it returned an empty list). `PortInfo::find_by_port` is now `PortInfo::holders_of` and returns every holder. New `proc_cli::ui::must_confirm`; `Printer::ask_confirm` no longer treats `--json` as a yes. The command structs changed their fields (`target` is a `Vec<String>`, `ports`' `range` is parsed, new `cmd` and `wide`), and `Process::kill_and_wait` returns `Result<()>`. `proc_cli::cli` and `proc_cli::version` are new modules. See the [full changelog](https://github.com/yazeed/proc-cli/blob/main/CHANGELOG.md) for the list
- **Help and docs examples never pair `--yes` with a name.** `--yes` appears only with a `:port` or a PID; a name is shown with `--dry-run`, or without `--yes` so it asks first. A test reads the docs and fails on a name next to `--yes`. proc has no wildcards: an unquoted `node*` is expanded by your shell, and `--cmd` is the way to a partial match
- **CI fails when a line or a flag has no test.** The coverage gate now fails the build below 100% line coverage of `src/`, merged across Linux, macOS and Windows, and when a long or short flag of a process command has no test. The gate's report also prints each OS's own total, for information only: the merged 100% stays the only rule
- **Every CI job has a time limit**, so a hung test fails the job instead of holding a runner for up to six hours
- **The agent skill is rewritten for 2.0.0** around a safety model: what only reads, what can be undone and what ends a process; ranked rules (a process is yours only if you started it, a name is a search and never approval, preview with `--dry-run --json` and show the user, `--yes` is the user's consent to one list); and what to do on exit 4. It asks before touching what it didn't start. New `evals.md` lists twelve tasks with what the agent must and must never do
- **A bare `proc` orients you** instead of listing all 19 commands: the idea that a target is the same everywhere, and four commands that run exactly as printed
- **One process is always one line.** The process table truncates to the terminal width instead of wrapping, long directories keep their root and their tail, and `proc watch` uses the same layout
- **Website redesign ([proc-cli.com](https://proc-cli.com)).** A new layout and type, light and dark themes, an interactive command reader on the home page, a sidebar of commands, and a changelog sidebar of versions. Page titles, headings and tables use sentence case
- **`proc wait` notices an exit within a quarter second**, instead of checking only every `--interval`. `--interval` now sets how often the status line is printed
- **`proc stop` asks every process at once and waits for them together**, so several processes share one `--timeout`
- **`proc ports` and `proc on :port` show full process names on macOS** (lsof cut them to 9 characters)
- **`proc stuck` needs a process to stay stuck.** It must have run longer than `--timeout` and, in two readings a second apart, use over 50% CPU or be blocked in uninterruptible sleep. `stuck` now takes about 2 seconds
- **Port lookups on Linux need nothing installed.** proc reads the kernel's socket tables in `/proc` instead of running `ss`, so they work on minimal systems without iproute2, and the Docker image no longer installs it

**Added**

- **Several targets can be separate arguments.** `proc kill 1234 5678 :8080` works everywhere proc took a comma-separated list: `kill`, `stop`, `freeze`, `thaw`, `free`, `on`, `why`, `wait`, `unstick`, `watch` and the names of `list`. Separate arguments and comma lists mix, and a process named twice is handled once. `--in` takes the next word as its directory unless it starts with `-`, so put it after the targets or write `--in=DIR`
- **`--cmd` matches names the old way.** `proc kill serve --cmd` matches any process with `serve` in its name or full command line, like `pkill -f`. It is on every command that takes a name target or `--by`, and has no short form. When a name matches nothing but some command lines have it, the not-found message says so
- **`--wide` / `-w` on `list`, `by`, `in`, `for`, `stuck`, `orphans` and `watch`**: prints directories and arguments in full instead of fitting them to the terminal
- **[FAQ page](https://proc-cli.com/faq)**: 16 answers to the most searched process and port questions, each with the proc command and the classic alternative
- **Blog post**: [What's new in proc](https://proc-cli.com/posts/whats-new-in-proc)
- **Structured data and a favicon** on the website: SoftwareApplication, FAQPage, BreadcrumbList, post authors, social card images, and `favicon.ico`, `favicon.svg` and an `apple-touch-icon.png`

**Deprecated**

- **Comma-separated targets** (`proc kill :3000,:8080`). They still work throughout 2.x, and a command that uses one now prints a single `note:` on stderr naming the fix, built from your own targets: `note: comma-separated targets are deprecated and will be removed in a future major release; pass them as separate arguments: proc kill :3000 :8080`. It appears in human output only, so `--json` output is unchanged on stdout and stderr, and it is coloured on a terminal unless `NO_COLOR` is set. Separate arguments are the recommended form and commas will be removed in a future major release

**Removed**

- **Printing helpers and library functions nothing called**: `Printer::error`, `Printer::print_ports`, `Printer::print_port_info`, `Printer::print_kill_result`, `resolve_target_single` and `Process::wait`
- **Unused dependencies `tokio`, `anyhow` and `indicatif`**; builds are smaller and faster

**Fixed**

- **`proc free` called a port free when a copy of the holder took it back a moment later.** A port now counts as free only when it reads free in two looks a quarter of a second apart
- **A port held by several processes was handled as if one held it** (for example `127.0.0.1` and `[::1]`, or a master and its forked workers). A `:port` now means every process listening on it, in `kill`, `stop`, `free`, `on`, `info`, `wait`, `tree`, `watch` and `why`. `on :3000 --json` keeps `process` as the first holder and adds `processes`
- **Windows never listed IPv6 listeners, and macOS reported them differently.** All three systems now report `::1` and `::` (thanks @gtwatts, #1)
- **`proc kill --graceful` reported success on Windows when nothing happened**, and **`proc unstick --force` on Windows reported an already-gone process as failed**
- **`proc stuck` never found a stuck process on Windows**, and targeted `unstick` never saw one as stuck. CPU is now measured the way `list` and `info` do on every OS
- **`proc tree <name>` and `proc watch <name>` listed the shell that launched them.** Name matching now skips proc's ancestors in every command
- **`--in` found nothing when the path was a symlink or not in the OS's own form** (`/tmp` on macOS, 8.3 short names on Windows)
- **`proc stuck --timeout N` needed a process to be N+1 seconds old**, and **`proc for <file>` found nothing on Windows**
- **Not-found messages no longer nest a sentence inside a sentence or put the filter note inside the quotes**: `No process found matching 'node' (no matches with specified filters)`
- **proc could crash on a non-ASCII path, process name or argument.** Truncation now counts display columns and never splits a character
- **`proc stop`, `orphans --kill` and `stuck --kill` could hang forever** on a zombie whose parent didn't reap it; waiting after SIGKILL is limited to 5 seconds
- **Zombies counted as running on Linux and were never listed on macOS**
- **A reused PID counted as the original process**: `wait`, `stop` and the others now compare the start time too
- **`wait --timeout`, `free --wait` and `watch --interval` edge cases**: `--timeout 1` took 5 seconds, `--wait` wasn't a maximum, and `nan`, `inf`, a negative number or `0` crashed or busy-looped `watch`; they now exit 4 or are bounded
- **`proc ports --range` ignored a range it couldn't read**, and **a mistyped port such as `:70000` was searched for as a name**; both now exit 4
- **IPv6 addresses on Linux came out as `]`**, so `ports --exposed` left out ports listening on `::`
- **`proc unstick <target>` never tried**, and **CPU readings were wrong** (a process using a whole core showed as about 0.4%). `list`, `by`, `in`, `for`, `info`, `on`, `tree`, `orphans` and `wait -v` now measure CPU over 0.2 s before they show, filter or sort by it
- **Name matching read escaped text in some places and the raw text in others**, so `--by` could drop a process `find_by_name` found

**Security**

- **Signals can't reach a process that reused the PID.** Every signal first checks that the PID still belongs to the same process, by its start time
- **Process names from lsof can't inject terminal escapes or crash proc (macOS)**
- **Process data can't control the terminal.** Names, command lines, working directories, executable paths and users could carry escape sequences that recolour, retitle or rewrite the terminal of whoever ran `proc list`, `info`, `ports` or `watch`. Control characters are now shown as visible escapes, in every view and in JSON

## 1.14.5 — 2026-10-25

**Changed**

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

**Fixed**

- **Uptime of about 56 years for other users' processes on macOS.** proc can't read their start time, and the system reports it as 0, so `start_time` was `0`, `uptime_secs` was roughly the time since 1970, and `--min-uptime` always matched them. On one Mac that was 233 of 1,516 processes, including `launchd`. Their start time and uptime are now reported as unknown: left out of JSON, `-` in tables, and never matched by `--min-uptime`
- **`--status` with an unknown value matched every process**, so a typo such as `--status stoped` listed everything. It now exits 4 and lists the valid values (`running`, `sleeping`, `stopped`, `zombie`); `stop`, `sleep` and any letter case still work. The same filter is shared by `list`, `by`, `in`, `for` and `tree`, which each had their own copy
- **Windows: `proc stop --signal` ignored the signal** and sent an ordinary stop. Windows has no signals, so `--signal` now exits 4 there with an explanation

## 1.14.4 — 2026-10-25

**Fixed**
- **Linux: threads were listed as processes.** `list`, `by`, `in`, `orphans`, `stuck`, `watch` and name targets listed every thread of a process as a separate entry, with the process's command line. A Node dev server, for example, showed up a dozen times, and a name target such as `proc kill node` resolved those extra entries too. Only processes are listed now. macOS and Windows were not affected
- **`proc orphans` and `proc stuck`** printed two headlines for one result ("⚠ Found 2 orphaned processes", then "✓ Found 2 processes"). They now print one

**Changed**
- **New demo recording** (README GIF and website video). It tells one story:
  - `npm run dev` fails because port 3000 is taken
  - `proc on`, `proc why` and `proc free` find the old tmux session holding the port and free it
  - `proc orphans` finds the leftovers, shows them as JSON, and cleans them up after a confirmation

  It's recorded in a staged project (`demo/`), so the recording tool's own processes no longer appear, and it's larger and easier to read. To regenerate it, run the two commands at the top of `demo.Dockerfile`
- **`.dockerignore`** keeps `target/` and other unused folders out of Docker build contexts

## 1.14.3 — 2026-10-25

**Changed**
- **Repository renamed to [`yazeed/proc-cli`](https://github.com/yazeed/proc-cli)**, matching the crate, the npm package, the agent skill and proc-cli.com. Old `github.com/yazeed/proc` links, git remotes and release downloads redirect, so existing installs keep working. Install commands now use the new name: `npx skills add yazeed/proc-cli`, `/plugin marketplace add yazeed/proc-cli`, `nix profile install github:yazeed/proc-cli`. The Homebrew command is unchanged (`brew install yazeed/proc/proc`)
- **Docker image published as `yazeed/proc-cli`.** Docker Hub can't rename repositories, so each release also pushes the same image to `yazeed/proc`, and `docker pull yazeed/proc` keeps getting updates

**Removed**
- **`Formula/proc.rb` and `pkg/scoop/proc.json`**: hand-maintained copies left over from before publishing was automated (frozen at 1.2.2 and 1.3.3 since January). Releases have written the real Homebrew formula and Scoop manifest to `yazeed/homebrew-proc` and `yazeed/scoop-bucket-proc` ever since; nothing read these

## 1.14.2 — 2026-10-25

**Fixed**
- **`proc stop --signal`** only checked the signal name after the dry run and the confirmation prompt. `--dry-run` reported success for a signal the real run rejects (`--signal 9`), and without `--yes` you confirmed before being told the name was invalid. An unknown signal now exits 4 straight away, with or without `--dry-run`

**Changed**
- **Website** moved to [proc-cli.com](https://proc-cli.com). The old `yazeed.github.io/proc` address redirects there
- **PHILOSOPHY.md** describes proc as it is today: every command in the grammar, the JSON and exit-code contract shared by people, scripts and agents, how targets are read without guessing, and `--kill` on `orphans`/`stuck`

## 1.14.1 — 2026-10-25

**Fixed**
- **`proc in <dir>`** exited 4 ("Directory not found") when the directory had been deleted, even with processes still running in it, such as a dev server left behind in a removed git worktree. It now lists them. A missing path with nothing running in it still exits 4, as a typo
- **Linux: processes in a deleted directory** reported their `cwd` as `<dir> (deleted)`, which the kernel appends, so `--in <dir>` never matched them. `cwd` now shows the plain path, as on macOS, and `--in` matches it

**Changed**
- **Skill**: tells agents when to reach for proc. It covers:
  - a fuller description of situations that trigger the skill (a busy port, `EADDRINUSE`, leftover dev servers and headless browsers, a slow machine)
  - a table of the shell commands proc replaces (`lsof`, `ps | grep`, `pkill`, `kill`)
  - playbooks for a busy port, cleaning up background work, checking for leftovers before finishing, a slow machine, and clean restarts
  - safety rules for not touching other people's or other agents' processes
  - how to check the installed version and install proc
  - the command aliases, and the flags it was missing (`list --path`, `ports --local`, `tree --depth`/`--compact`, `orphans --kill`)
  - new gotchas: `kill`/`stop` don't signal children, how to find processes left running in a deleted directory, and an orphan isn't necessarily abandoned
- **Release checklist**: triggers a skills.sh refresh after publishing, since skills.sh only re-reads the repo when someone installs the skill

## 1.14.0 — 2026-10-25

**Added**
- **Uptime in process output**: every process in JSON has `uptime_secs`; tables from `list`, `by`, `in` and the other process lists show an `UPTIME` column on terminals at least 100 columns wide, and `--verbose` prints it
- **`proc inspect`**: alias of `proc info`, next to `i`
- **Skill**: explains that inspecting a process means `proc info` (or `proc inspect`) and what it reports, that `by` takes one pattern while `list` takes comma-separated ones, and that `start_time` is a timestamp while `uptime_secs` is the duration

**Changed**
- **Release checklist**: after publishing, upgrades the local Homebrew `proc` on its own (`brew upgrade yazeed/proc/proc`) and checks its version

## 1.13.4 — 2026-10-25

**Fixed**
- **Linux binaries** failed to start on anything older than Ubuntu 24.04 (`GLIBC_2.39 not found`, e.g. on Debian 12), because they were built on the `ubuntu-latest` runner and linked against its glibc. They are now static musl builds (`x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl`) with no glibc dependency. Tested on x86_64 and ARM64 with Amazon Linux 2, Debian 10, 11 and 12, Ubuntu 20.04 and Alpine 3.20. File names are unchanged, so the curl install, npm, Homebrew on Linux and cargo-binstall pick them up as before
- **Docker image**: `on :port`, `ports` and `free` failed with `Failed to run ss: No such file or directory`, because the image didn't include `ss`, which port lookups use on Linux. The image now installs `iproute2`. The documented `docker run` command adds `--net=host`, which port lookups need to see the host's ports
- **`user`** showed the numeric user ID (e.g. `"501"`) in JSON, `info`, `list` and `watch`. It now shows the user name, and falls back to the ID when the ID has no name on the system. Scripts that read `user` as a number need updating

**Changed**
- **CI** builds the same Linux targets as a release, including ARM64, so a broken release build shows up on every push instead of at tag time
- **cargo-binstall**: musl hosts (Alpine) now resolve to the Linux release files
- **Release checklist**: runs the published Linux binaries on Debian 11 and Alpine

## 1.13.3 — 2026-10-24

**Fixed**
- **`npm install proc-cli`** failed for every version with `Redirect to untrusted host: release-assets.githubusercontent.com`. GitHub now serves release downloads from that host, which the installer's allowlist didn't include. It is now allowed; the existing hosts and the SHA-256 checksum check are unchanged
- **npm 12**: install scripts no longer run by default, so the binary was never downloaded and `proc` crashed. The `proc` command now downloads and verifies the binary on first run when it is missing, with progress on stderr so `--json` output stays clean. If the package directory isn't writable, the binary goes to `~/.cache/proc-cli/<version>` (`%LOCALAPPDATA%\proc-cli\<version>` on Windows). A failed download during install no longer fails `npm install`; it is retried on first run
- **npm wrapper**: a `proc` killed by a signal now exits non-zero, and a binary that can't be started reports an error instead of crashing

**Changed**
- **Release checklist**: installs the npm package from a local tarball before tagging, and runs a real `npm install` after publishing

## 1.13.2 — 2026-10-24

**Changed**
- **npm publishing** uses Trusted Publishing (OIDC) from the release workflow instead of a stored token. The `NPM_TOKEN` secret is no longer used. The publish job runs on Node 24 with npm 11.5.1 or newer, as Trusted Publishing requires. 1.13.0 and 1.13.1 were not published to npm, so npm goes from 1.12.3 to 1.13.2

## 1.13.1 — 2026-10-24

**Fixed**
- **Docker image**: the binary failed to start (`GLIBC_2.39 not found`) on both amd64 and arm64, since at least 1.12.3. The build stage used `rust:latest`, which moved to Debian trixie, while the runtime stage is `debian:bookworm-slim` (glibc 2.36). The build stage now uses `rust:1-bookworm`
- **Release workflow**: the crates.io and npm publish steps reported success even when publishing failed, because the result was piped through `tee` without `pipefail`. This hid that 1.13.0 was never published to npm

## 1.13.0 — 2026-10-24

A consistent JSON and exit-code contract: every command prints one JSON document, `action` is always the command name, and `"success": false` always comes with a non-zero exit code. Scripts that relied on the old behaviour should check the **Changed** entries below.

**Changed**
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

**Fixed**
- **`proc why --json`** prints a JSON error and exits 2 when nothing is found, instead of printing nothing and exiting 0; multiple targets print one document instead of one per target
- **`proc kill --json`** no longer prints a second JSON error document after a partial failure
- **Error `action`** uses the canonical command name when an alias is used (`proc k` → `"kill"`)
- **JSON errors** are detected for short-flag clusters such as `-yj`
- **Human output**: "Stopped" instead of "Stoped"
- **Agent skill**: `SKILL.md` covers `proc for`, `proc in`, `proc unstick`, `--ancestors`, `--graceful`, `--exposed`/`--local`/`--range`, `--status`, `--min-uptime`, `--parent`, with a per-command filter table and the bounded `proc watch --json` stream; `reference.md` adds the `on <PID>`, `tree --ancestors`, `--dry-run`, `unstick`, and `watch` shapes
- **Plugin manifest**: `.claude-plugin/marketplace.json` version kept in sync and added to the release checklist

**Added**
- **Docs**: agent skill install instructions (`npx skills add yazeed/proc`, Claude Code plugin) in README and the install page; exit code table in README and the commands page
- **Tests**: JSON contract integration tests (`tests/cli_json.rs`)

## 1.12.3 — 2026-05-03

**Fixed**
- **Clippy**: Use `sort_by_key` instead of `sort_by` for name sorting (Rust 1.95+ lint)

## 1.12.2 — 2026-03-30

**Security**
- **npm install script hardened**: SHA-256 checksum verification, redirect host pinning, `execFileSync` (no shell injection), dead code removed

**Fixed**
- **README**: SafeSkill badge, correct badge ordering
- **Skills**: Added `proc for` and empty result JSON schemas to reference
- **Rust docs**: Added `wait`, `free`, `why`, `freeze/thaw`, `--signal`, `--json` to Quick Start and Features

## 1.12.1 — 2026-03-27

**Fixed**
- **CI**: Upgrade to `softprops/action-gh-release@v2` — v1 fails with immutable releases enabled

## 1.12.0 — 2026-03-27

**Added**
- **`proc wait`**: Block until process(es) exit — the pipe-friendly replacement for `while ps aux | grep ... | grep -v grep; do sleep; done`
  - `proc wait node` — wait until all node processes exit
  - `proc wait :3000 --timeout 60` — wait up to 60s for port process to exit
  - `proc wait node -n 10 -q` — check every 10s, quiet mode for scripting
  - Supports `--in`, `--by`, `--json`, `--verbose` like other commands
  - Reports each process as it exits, with elapsed time
  - JSON output includes per-process exit timing and timeout status

**Fixed**
- **`--by` now matches full command line**: The `--by` filter across all commands now matches against both process name AND command line arguments (consistent with how positional targets and `proc by` work). Previously `proc wait node --by KXBTCD` would not match a process whose args contained "KXBTCD" — now it does. Affects: kill, stop, freeze, thaw, info, tree, stuck, unstick, orphans, wait, on, watch, for
- **JSON output for empty results**: Commands that find nothing (`stuck`, `orphans`, `free` when ports already free) now output `{"action":"...", "success":true, "count":0, "message":"..."}` in JSON mode instead of empty stdout
- **Consistent JSON envelopes**: `on` (name target), `for`, `why` now wrap results in `{"action":"...", "success":true, "count":N, "results":[...]}` instead of outputting bare arrays
- **Consistent JSON action field**: All commands now use lowercase action names (`"kill"`, `"stop"`, `"freeze"`, `"resume"`) instead of mixed-case past-tense verbs (`"Killed"`, `"Stopped"`)
- **Command-specific action names**: `by`, `in`, `stuck`, `orphans` now report their own command name as the JSON `action` field instead of generic `"list"`
- **`wait` timeout no longer double-outputs JSON**: Previously emitted both a WaitOutput and an error envelope; now emits a single `{"success":false, "timed_out":true, ...}` object
- **Error envelope includes `action` field**: JSON error responses now include the command name (e.g. `{"action":"kill", "success":false, "error":"...", "exit_code":2}`)
- **`watch` JSON includes `success` field**: Consistent with all other commands
- **`tree --ancestors` uses `action: "tree"`**: Consistent regardless of `--ancestors` flag
- **Ancestor chain exclusion**: Name matching now excludes the entire ancestor process chain (up to 10 levels) instead of just the immediate parent. Prevents false matches in deep shell environments (IDE → terminal → shell → shell wrapper → proc)

**Changed**
- **Shared `matches_by_filter`**: Extracted the `--by` matching logic into `core::filters::matches_by_filter()`, replacing 14 inline copies with a single consistent implementation
- **Agent Skills**: Added `proc wait` to skill reference, added "Agent/Pipe Readiness" section documenting which commands are safe for agents vs interactive-only
- **`src/lib.rs`**: Clarified `watch` as interactive TUI, `wait` as pipe-friendly blocking

**Updated**
- Updated dependencies (`mio`, `roff`, `unicode-segmentation`, `wasm-bindgen`)

## 1.11.0 — 2026-03-23

**Changed**
- **CLAUDE.md**: Added explicit rules requiring user approval before every push, tag, and release. Added mandatory RELEASE.md checklist compliance for all versions including patches

**Updated**
- Updated dependencies (`itoa`, `unicode-segmentation`)

## 1.10.1 — 2026-03-23

**Fixed**
- **Parent shell self-matching**: Name-based searches (`proc by`, `proc on <name>`, `proc tree <name>`) no longer match the parent shell process whose command line contains proc's own arguments. Previously, `proc on :99999 --json` would match the shell running proc instead of returning "not found". Now correctly returns exit code 2 with a JSON error

## 1.10.0 — 2026-03-23

**Added**
- **JSON error envelope**: With `--json`, errors now output `{"success":false, "error":"...", "exit_code":N}` to stdout instead of plain text to stderr — enables reliable machine parsing by LLMs and scripts
- **Agent Skills**: `skills/proc-cli/SKILL.md` — Claude Code skill for process management with proc. Includes structured command reference, JSON output schemas, and LLM usage guidelines. Compatible with the [Agent Skills](https://agentskills.io) open standard

## 1.9.1 — 2026-03-16

**Fixed**
- **Windows build**: Gate unix-only imports behind `#[cfg(unix)]` in `freeze.rs` and `thaw.rs` — fixes unused import errors with `-D warnings` on Windows CI

## 1.9.0 — 2026-03-16

**Added**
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

**Changed**
- **Core**: Added `Process::send_signal()` for arbitrary Unix signal delivery
- **Core**: Added `Process::find_orphans()` for orphan detection with system process filtering

**Updated**
- Updated dependencies (`clap`, `sysinfo`, `libc`, `tempfile`, and others)

## 1.8.1 — 2026-03-06

**Fixed**
- README demo image: use absolute URL so it renders on Docker Hub, crates.io, and npm

**Added**
- GitHub Pages blog with 7 technical posts
- Install page with all platforms, shell completions, and man page setup
- Blog redesign: terminal editorial theme with syntax highlighting and SEO meta tags

## 1.8.0 — 2026-03-06

**Added**
- `proc watch`: real-time process monitoring with auto-refresh
  - aliases: `proc top`, `proc w`
  - configurable interval (`-n`), sort (`-s`), limit (`-l`)
  - combines with `--in`, `--by`, `--min-cpu`, `--min-mem`
  - alternate screen with clean terminal restore on exit
  - NDJSON output (`--json`) for streaming
  - non-TTY detection: single snapshot when piped

**Fixed**
- multi-target "not found" output consolidated into single warning

## 1.7.4 — 2026-03-01

**Fixed**
- self-exclusion: proc no longer shows itself in results

## 1.7.3 — 2026-02-26

**Added**
- working directory in output: see which project folder a process runs from

**Changed**
- table `PATH` column replaced with `DIR` (working directory)

---

[Full changelog on GitHub](https://github.com/yazeed/proc-cli/blob/main/CHANGELOG.md), including unreleased changes
