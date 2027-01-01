# proc-cli

Semantic CLI tool for process management. Target by port, PID, name or path.

See what's running and why, find what's holding a file, a folder or a port, and stop it, in one command you'd guess on the first try. The same commands and the same JSON on macOS, Linux, Windows, FreeBSD and NetBSD.

## Install

```bash
pip install proc-cli
pipx install proc-cli
uv tool install proc-cli
```

Other ways to install proc-cli (Homebrew, winget, Scoop, apt, dnf, npm, cargo and more): [proc-cli.com/install](https://proc-cli.com/install).

## Usage

```bash
proc list                 # what's using the CPU?
proc on 1234              # what is PID 1234, and what does it listen on?
proc why 1234             # what started it?
proc in .                 # what's running from this project?
proc for /mnt/usb -r      # what keeps this mount busy?
proc kill node --in .     # stop this project's node processes (asks first)
proc free :3000           # free port 3000
```

Every command takes the same targets: a name (`node`, matched as the whole name), a PID (`1234`) or a port (`:3000`), as separate arguments in any mix. Commands that change processes show what they will touch and ask first. Habits from other tools get a tip, not a guess: `proc kill 3000` tells you a port is `:3000` and never kills what is on it.

## Documentation

**[All commands on proc-cli.com](https://proc-cli.com/commands)** · [GitHub](https://github.com/yazeed/proc-cli)

## About

The wheel holds the native `proc` binary for your platform, the same file as the one on the GitHub release, written in Rust. No Python code runs: `proc` is the binary itself, and pip puts it on your PATH.

Wheels are published for macOS (Apple silicon and Intel), Linux (x86_64 and ARM64, glibc and musl, so Alpine too) and Windows (x86_64). On any other platform pip finds no wheel; FreeBSD and NetBSD users take the binaries from the [releases page](https://github.com/yazeed/proc-cli/releases).

## License

MIT
