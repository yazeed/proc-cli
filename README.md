<h1 align="center">proc-cli</h1>

<p align="center"><strong>Semantic CLI tool for process management. Target by port, PID, name or path.</strong></p>

<p align="center">
  See what's running and why, find what's holding a file, a folder or a port, and stop it, in one command you'd guess on the first try.<br />
  The same commands and the same JSON on all five systems it runs on.
</p>

<p align="center">
  <a href="#where-it-runs"><img src="https://img.shields.io/badge/macOS-1e1e2e?style=for-the-badge&logo=apple&logoColor=white" alt="macOS" /></a>
  <a href="#where-it-runs"><img src="https://img.shields.io/badge/Linux-1e1e2e?style=for-the-badge&logo=linux&logoColor=white" alt="Linux" /></a>
  <a href="#where-it-runs"><img src="https://img.shields.io/badge/Windows-1e1e2e?style=for-the-badge&logo=data:image/svg%2bxml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCI+PHBhdGggZmlsbD0id2hpdGUiIGZpbGwtcnVsZT0iZXZlbm9kZCIgZD0iTTMgNGgxOHYxNkgzek01IDloMTR2OUg1eiIvPjwvc3ZnPg==" alt="Windows" /></a>
  <a href="#where-it-runs"><img src="https://img.shields.io/badge/FreeBSD-1e1e2e?style=for-the-badge&logo=freebsd&logoColor=white" alt="FreeBSD" /></a>
  <a href="#where-it-runs"><img src="https://img.shields.io/badge/NetBSD-1e1e2e?style=for-the-badge&logo=netbsd&logoColor=white" alt="NetBSD" /></a>
  <a href="#where-it-runs"><img src="https://img.shields.io/badge/Docker-1e1e2e?style=for-the-badge&logo=docker&logoColor=white" alt="Docker" /></a>
</p>

<p align="center"><sub>Apple silicon and Intel Macs · x86_64 and ARM64 Linux · x86_64 Windows, FreeBSD and NetBSD · amd64 and arm64 images</sub></p>

<p align="center">
  <a href="https://github.com/yazeed/proc-cli/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/yazeed/proc-cli/ci.yml?branch=main&label=CI" alt="CI" /></a>
  <a href="https://github.com/yazeed/proc-cli/actions/workflows/ci.yml"><img src="https://img.shields.io/badge/line%20coverage-100%25-brightgreen" alt="Line coverage: 100%, enforced by CI" /></a>
  <a href="https://github.com/yazeed/proc-cli/releases/latest"><img src="https://img.shields.io/github/v/release/yazeed/proc-cli?label=release" alt="Latest release" /></a>
  <a href="https://github.com/yazeed/proc-cli/releases"><img src="https://img.shields.io/github/downloads/yazeed/proc-cli/total?label=downloads" alt="Release downloads" /></a>
  <a href="https://hub.docker.com/r/yazeed/proc-cli"><img src="https://img.shields.io/docker/pulls/yazeed/proc-cli?label=docker%20pulls" alt="Docker pulls" /></a>
  <a href="https://opensource.org/licenses/MIT"><img src="https://img.shields.io/badge/license-MIT-blue" alt="License: MIT" /></a>
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/yazeed/proc-cli/main/demo.gif" alt="proc-cli demo: proc list shows a node watcher using most of the CPU; proc why shows its terminal is gone; proc in . lists everything still running from the project, then the same as JSON; proc kill node --in . stops the project's four node processes after asking, and the dev server starts again" width="800" />
</p>

<p align="center"><sub>A file watcher stuck in a loop is using the CPU. proc-cli shows what started it, lists what else is still running from the project, and stops the project's node processes after showing them.</sub></p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#nineteen-commands-three-jobs">Commands</a> ·
  <a href="#for-scripts-and-coding-agents">Scripts and agents</a> ·
  <a href="https://proc-cli.com/commands">Docs</a> ·
  <a href="https://proc-cli.com/faq">FAQ</a> ·
  <a href="https://github.com/yazeed/proc-cli/blob/main/CHANGELOG.md">Changelog</a>
</p>

```bash
brew install yazeed/proc/proc        # macOS
winget install yazeed.proc-cli       # Windows
npm install -g proc-cli              # anywhere Node runs; or pip, cargo, apt, dnf, Nix, Docker
```

## One command instead of a pipeline

| Task | proc-cli | Without proc-cli |
|------|------|-------------|
| What's using the CPU? | `proc list` | `ps aux --sort=-%cpu \| head` (Linux), `ps aux -r \| head` (macOS) |
| What is PID 1234, and what does it listen on? | `proc on 1234` | `ps -p 1234 -o pid,ppid,user,etime,command`, then `lsof -a -p 1234 -iTCP -sTCP:LISTEN` |
| What started it? | `proc why 1234` | `ps -o ppid= -p 1234`, repeated up the chain |
| What's running from this project? | `proc in .` | `lsof -d cwd \| grep "$PWD"` |
| What keeps this mount busy? | `proc for /mnt/usb -r` | `lsof /mnt/usb` or `fuser -vm /mnt/usb` (a whole mount only); `lsof +D <dir>` (slow) |
| Stop this project's node processes | `proc kill node --in .` | `ps aux \| grep node`, check each one, then `kill` the PIDs |
| What's on port 3000? Free it | `proc free :3000` | `lsof -i :3000 -t \| xargs kill && sleep 1 && lsof -i :3000` |
| Wait for a process to exit | `proc wait 1234` | `while kill -0 1234 2>/dev/null; do sleep 1; done` |
| Find leftovers (not on Windows) | `proc orphans --in .` | No standard tool |

Every command takes the same targets: a name (`node`, matched as the whole name), a PID (`1234`) or a port (`:3000`), as separate arguments in any mix. `proc in` finds processes by folder, and most other commands take `--in` to keep to one. Habits from other tools get a tip, not a guess: `proc kill 3000` tells you a port is `:3000` and never kills what is on it.

[Full comparison with lsof, fuser, kill-port and fkill &rarr;](https://proc-cli.com/posts/proc-vs-lsof-fuser-killport-fkill/)

## It asks before it changes anything

- **Looking is free.** The finding commands only read.
- **Changing asks first.** `kill`, `stop`, `free` and the others show what they will touch and wait for a yes. `--dry-run` shows the list and does nothing else.
- **`--json` is not a yes.** A script or agent that runs a changing command without `--yes` gets exit 4, nothing changed, and the list it would have touched.
- **A name means the whole name.** `proc kill node` leaves `Claude Helper` alone. Add `--cmd` for the looser, `pkill -f` style match, which is how a script is found: `proc by server.py --cmd`, since its process is named `python`.

```bash
proc kill node --in . --dry-run   # what would stop, in this project only
proc stop 1234                    # asks first
proc free :3000 --yes             # a port you have seen: no question
```

## Install

proc-cli is one binary with nothing to install beside it. Use the package manager you already have; it updates proc-cli along with everything else.

| System | Install |
|--------|---------|
| macOS | `brew install yazeed/proc/proc` |
| Windows | `winget install yazeed.proc-cli`, or Scoop: `scoop bucket add proc https://github.com/yazeed/scoop-bucket-proc && scoop install proc` |
| Debian, Ubuntu | [proc-cli's apt repository](https://proc-cli.com/apt/), or on Ubuntu 22.04 to 26.10 the PPA: `sudo add-apt-repository ppa:yazeedaloyoun/proc-cli && sudo apt install proc-cli` |
| Fedora, RHEL | `sudo dnf copr enable yazeed/proc-cli && sudo dnf install proc-cli` (also AlmaLinux, Rocky and Amazon Linux 2023) |
| Arch Linux | `yay -S proc-cli-bin` (release binary) or `yay -S proc-cli` (from source); AUR, community-maintained |
| FreeBSD | `pkg install proc-cli` on x86_64 and aarch64 from the `latest` package branch, or the port `sysutils/proc-cli` ([how](https://proc-cli.com/install#freebsd-and-netbsd)) |
| NetBSD | pkgsrc's `sysutils/proc-cli` |
| Nix, NixOS | `nix profile install nixpkgs#proc-cli`, or the flake at the release's tag: `nix profile install github:yazeed/proc-cli/v2.6.1` (Linux and Apple-silicon macOS; on an Intel Mac `v2.5.0`, the last it builds there) |
| Any Linux, FreeBSD, NetBSD | `curl -fsSL https://raw.githubusercontent.com/yazeed/proc-cli/main/install.sh \| bash` (`sh` on the BSDs) |
| Node, Python, Rust | `npm install -g proc-cli` (or bun) · `pip install proc-cli` (or pipx, `uv tool install`) · `cargo install proc-cli` (or `cargo binstall`) |
| Docker | `docker run --rm -it --pid=host --net=host --cap-add SYS_PTRACE --security-opt apparmor=unconfined yazeed/proc-cli` |
| Release files | `.deb`, `.rpm` and binaries on the [releases page](https://github.com/yazeed/proc-cli/releases/latest) |

<p>
  <a href="https://crates.io/crates/proc-cli"><img src="https://img.shields.io/crates/v/proc-cli?label=crates.io" alt="crates.io" /></a>
  <a href="https://www.npmjs.com/package/proc-cli"><img src="https://img.shields.io/npm/v/proc-cli?label=npm" alt="npm" /></a>
  <a href="https://pypi.org/project/proc-cli/"><img src="https://img.shields.io/pypi/v/proc-cli?label=PyPI" alt="PyPI" /></a>
  <a href="https://github.com/microsoft/winget-pkgs/tree/master/manifests/y/yazeed/proc-cli"><img src="https://img.shields.io/winget/v/yazeed.proc-cli?label=winget" alt="winget" /></a>
  <a href="https://github.com/yazeed/scoop-bucket-proc"><img src="https://img.shields.io/scoop/v/proc?bucket=https://github.com/yazeed/scoop-bucket-proc&label=scoop" alt="Scoop" /></a>
  <a href="https://aur.archlinux.org/packages/proc-cli-bin"><img src="https://img.shields.io/aur/version/proc-cli-bin?label=AUR" alt="AUR" /></a>
  <a href="https://hub.docker.com/r/yazeed/proc-cli"><img src="https://img.shields.io/docker/v/yazeed/proc-cli?sort=semver&label=docker" alt="Docker" /></a>
</p>

[proc-cli.com/install](https://proc-cli.com/install) has every channel with who maintains it and how it updates, the manual downloads, and what the Docker flags are for. The Nix package and the `.deb` and `.rpm` files install the man pages and the bash, zsh and fish completions; with anything else, [add them in one line each](https://proc-cli.com/install#shell-completions).

### Where it runs

| System | CPUs | Notes |
|--------|------|-------|
| macOS | Apple silicon, Intel | |
| Linux | x86_64, ARM64 | Statically linked, so it also runs on Alpine and on older releases such as Debian 10, Ubuntu 20.04 and Amazon Linux 2. Reads everything from `/proc` |
| Windows | x86_64 | Everything except `freeze`, `thaw`, `orphans` and `stop --signal`, which exit 4 there |
| FreeBSD, NetBSD | x86_64 (other CPUs: `cargo install proc-cli`) | Uses `sockstat` and `fstat` from the base system |
| Docker | linux/amd64, linux/arm64 | The same binary on distroless; `COPY --from=yazeed/proc-cli /usr/local/bin/proc /usr/local/bin/proc` adds it to your own image |

proc-cli is for processes and ports on the machine it runs on, not for containers, system services or remote hosts ([why](https://github.com/yazeed/proc-cli/blob/main/PHILOSOPHY.md)).

## Nineteen commands, three jobs

Almost every command also takes `--in` to stay inside one project, `--json` for scripts, and, when it changes something, `--dry-run`. [Every flag, and what each command prints &rarr;](https://proc-cli.com/commands)

### Find out

Read-only. Nothing is touched.

| Command | Alias | What it does |
|---------|-------|--------------|
| `on <target>` | `:` | What's on a port, or which ports a process uses |
| `why <target>` | | Trace what started a process (why is this port busy?) |
| `for <file>` | `f` | Processes running a program or holding a file open |
| `by <name>` | `b` | Processes with this name |
| `in <path>` | | Processes working in this directory or a folder below it |
| `list` | `l`, `ps` | All processes |
| `info <target>` | `i`, `inspect` | Everything about one process |
| `ports` | `p` | All listening TCP ports |
| `tree` | `t` | Parents and children |
| `stuck` | `x` | Hung processes: busy or blocked, running longer than `--timeout` |
| `orphans` | `o` | Processes whose parent has exited (not on Windows) |

### Change it

Asks first, or previews with `--dry-run`.

| Command | Alias | What it does |
|---------|-------|--------------|
| `stop <target>` | `s` | Ask it to exit (SIGTERM, or `--signal`), force-kill after `--timeout` |
| `kill <target>` | `k` | End it now (SIGKILL; `--graceful` sends SIGTERM) |
| `free <:port>` | | Stop what holds the port and check the port is free |
| `freeze <target>` | | Pause it (SIGSTOP; not on Windows) |
| `thaw <target>` | | Resume it (SIGCONT; not on Windows) |
| `unstick` | `u` | Try to recover stuck processes (SIGCONT, then SIGINT); `--force` adds SIGTERM, then SIGKILL |

### Keep watching

| Command | Alias | What it does |
|---------|-------|--------------|
| `watch` | `w`, `top` | Live process table (`--json` streams one document per refresh) |
| `wait <target>` | | Block until the process(es) exit |

```bash
proc :3000                      # a port as the first word reads as `proc on :3000`
proc on 1234                    # what is PID 1234, and what ports is it using?
proc by node --in . --min-cpu 5 # node in this directory using >5% CPU
proc tree --min-cpu 5           # process tree, busy processes only
proc watch node                 # node processes, live
proc wait :3000 --timeout 60    # wait up to 60s for the process on port 3000 to exit
proc orphans --in .             # leftovers from this project
```

## For scripts and coding agents

Every command prints JSON with `--json`, errors included, and its exit codes always mean the same thing.

```bash
proc on :8080 --json | jq '.processes[] | {pid, cwd, uptime_secs}'
```

- **One document per command**, with `action` and `success`. An error carries `reason`, one fixed word to branch on (`not_found`, `permission_denied`, `needs_confirmation`, …).
- **Exit codes:** 0 success, 1 a failure, 2 not found, 3 permission denied, 4 nothing was done (invalid input, a confirmation is needed, or the system doesn't support it). [What each one covers &rarr;](https://proc-cli.com/commands#exit-codes)
- **Preview, then confirm.** A changing command run with `--json` and no `--yes` exits 4 with `"needs_confirmation": true` and the processes it would change; run it again with `--yes` and the receipt lists the same processes, each with its outcome.
- **Stable.** A key, its type and an exit code mean the same thing for a whole major release. [Full schemas &rarr;](https://github.com/yazeed/proc-cli/blob/main/skills/proc-cli/reference.md)

### Agent skill

Teach your coding agent (Claude Code, Codex, Cursor, Gemini CLI and others) when to reach for proc-cli and how to use it safely:

```bash
npx skills add yazeed/proc-cli
```

In Claude Code it is also a plugin: `/plugin marketplace add yazeed/proc-cli`, then `/plugin install proc-cli@proc-cli`. The skill follows the [Agent Skills](https://agentskills.io) standard. [What it teaches, and prompts to try &rarr;](https://proc-cli.com/skill)

[![Skills installs](https://skills.sh/b/yazeed/proc-cli)](https://www.skills.sh/yazeed/proc-cli)
[![Socket](https://badge.socket.dev/npm/package/proc-cli)](https://socket.dev/npm/package/proc-cli)

## Documentation

| Page | What's there |
|------|--------------|
| [Commands](https://proc-cli.com/commands) | Every command and flag, the filters, and what each one prints |
| [Messages](https://proc-cli.com/commands/messages) | What each warning and error means, and what to do about it |
| [Install](https://proc-cli.com/install) | Every channel, the completions and the man pages |
| [FAQ](https://proc-cli.com/faq) | Killing what's on a port on each system, EADDRINUSE, zombies and orphans, exit codes |
| [Agent skill](https://proc-cli.com/skill) | What the skill teaches your agent |
| [JSON reference](https://github.com/yazeed/proc-cli/blob/main/skills/proc-cli/reference.md) | Every JSON key, `reason` and exit code |
| [Rust library](https://docs.rs/proc-cli) | proc-cli is also a crate, `proc_cli` |
| [Changelog](https://github.com/yazeed/proc-cli/blob/main/CHANGELOG.md) | What changed in each release |

## Contributing

Build it with `cargo build --release`; the binary is `target/release/proc`. [CONTRIBUTING.md](https://github.com/yazeed/proc-cli/blob/main/CONTRIBUTING.md) explains how a change is tested, and [PHILOSOPHY.md](https://github.com/yazeed/proc-cli/blob/main/PHILOSOPHY.md) the principles every command is held to.

[![Star History Chart](https://api.star-history.com/chart?repos=yazeed/proc-cli&type=date&legend=top-left)](https://www.star-history.com/?repos=yazeed%2Fproc-cli&type=date&legend=top-left)

## License

MIT
