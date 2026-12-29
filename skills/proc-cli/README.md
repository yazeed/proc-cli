# proc-cli skill

This plugin teaches Claude to find, inspect and stop processes and ports with proc-cli, under a safety protocol: it previews with a dry run, shows you what it would touch, and acts by PID only after you approve anything it did not start. It works on macOS, Linux, Windows, FreeBSD and NetBSD. It is not for containers, system services or remote hosts.

## Install proc-cli first

The skill runs the `proc` command, so it needs proc-cli 2.4 or later. If it is missing, Claude asks you before installing it. To install it yourself, pick one:

```bash
brew install yazeed/proc/proc      # macOS, Linux
winget install yazeed.proc-cli     # Windows
cargo install proc-cli             # any system with Rust
npm install -g proc-cli            # any system with Node.js
```

[proc-cli.com/install](https://proc-cli.com/install) lists every other way, by system: Scoop, apt, dnf, pip, FreeBSD's pkg, pkgsrc, Nix and more.

## What it runs, sends and fetches

The plugin is text: `SKILL.md` and `reference.md`, with no code, hooks or servers. Claude runs only `proc` commands on your machine. The ones that read (`proc on`, `proc list`, `proc info` and the like) run freely; the ones that change a process (`stop`, `kill`, `free` and the like) run after a `--dry-run` preview and your yes, unless the process is one Claude started. proc-cli never connects to the network, and the plugin sends and fetches nothing. See the [privacy page](https://proc-cli.com/privacy).

[Documentation](https://proc-cli.com/skill) · [Source](https://github.com/yazeed/proc-cli) · [Issues](https://github.com/yazeed/proc-cli/issues) · MIT license
