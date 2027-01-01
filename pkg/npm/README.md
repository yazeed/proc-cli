# proc-cli

Semantic CLI tool for process management. Target by port, PID, name or path.

See what's running and why, find what's holding a file, a folder or a port, and stop it, in one command you'd guess on the first try. The same commands and the same JSON on macOS, Linux, Windows, FreeBSD and NetBSD.

## Install

```bash
npm install -g proc-cli
yarn global add proc-cli
pnpm add -g proc-cli
bun install -g proc-cli
```

Other ways to install proc-cli (Homebrew, winget, Scoop, apt, dnf, PyPI, cargo and more): [proc-cli.com/install](https://proc-cli.com/install).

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

This package downloads the native `proc` binary for your platform from the GitHub release and verifies its SHA-256 checksum. The binary is written in Rust for maximum performance.

The package has no install script. The download happens the first time you run `proc`, so that run needs network access. To download ahead of time, for example in an image that will run offline, run `node install.js` in the package directory. If the package directory isn't writable, the binary is stored in `~/.cache/proc-cli/<version>` (`%LOCALAPPDATA%\proc-cli\<version>` on Windows).

The `proc` command ends the way the binary did: with its exit code, or, when a signal ended it, by the same signal, so a shell and a script see what they would without npm.

## License

MIT
