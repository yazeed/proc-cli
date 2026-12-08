---
title: "What's new in proc-cli 2.2 to 2.5: one card for a process, and more places to get it"
lede: "Since 2.1, proc-cli shows one card for a process wherever you ask, says who can reach a port, finds what keeps a folder or mount busy, gives every command a man page, says why when the system refuses, and installs with apt, dnf, pip, pkgsrc and Nix."
description: "proc-cli 2.2 to 2.5: one card for a process, who can reach a port, what keeps a folder busy, a man page per command, and apt, dnf, pip, pkgsrc and Nix."
date: 2026-12-07
---

The [last post](/posts/whats-new-in-proc-2/) covered proc-cli up to 2.1.1. Since then 2.2.0, 2.3.0, 2.4.0 and 2.5.0 came out. They add: where a JSON name changed, the old one is still there, and the one value a script might match that changed is listed at the end. Here's what you'd notice.

## One card for a process

Ask about a process by its port, its PID or its name, and `proc on`, `proc info`, `proc for` and `proc why` all print the same card:

```text
$ proc on :4799
✓ Port 4799 is used by 1 process, reachable from this machine only

  Process:     python3 (PID 45204)
  Command:     python3 -m http.server 4799 --bind 127.0.0.1
  Directory:   /Users/dev/code/my-app
  Path:        /Users/dev/.local/bin/python3
  User:        dev
  Parent:      zsh (PID 45200)
  Status:      running
  Resources:   0.0% CPU, 27.8MB, 0s CPU time, 45 open files
  Started:     22:19:35 (up 3s)
  Children:    none
  Listening:   :4799 TCP on 127.0.0.1 (this machine only)
  Connections: none
```

Before 2.3, each of these showed different details under different labels. A line proc-cli couldn't read (another user's process, on macOS) is left out rather than shown as a zero. [Two readers](/posts/two-readers/) explains why.

Every process table now has the same columns too: `PID NAME USER CPU% MEM UPTIME COMMAND`. The command line tells ten `node` processes apart, and the uptime tells you which one you started a minute ago.

## Who can reach a port

A server bound to `127.0.0.1` answers only this machine; one bound to `0.0.0.0` answers the network. Every port now says which:

```text
$ proc ports --range 4799-4800
✓ Found 2 listening ports

 PORT  PROTO  ADDRESS    EXPOSURE  PID    NAME     UPTIME  COMMAND
 4799  TCP    127.0.0.1  local     45204  python3      3s  python3 -m http.se…
 4800  TCP    0.0.0.0    exposed   45205  python3      3s  python3 -m http.se…
```

`proc ports --exposed` lists only the ones the network can reach, and `proc on :port` also lists the connections to it.

A port held by another user's process (root's nginx on port 80, say) used to read as free. Now it's "in use, but proc can't see which process holds it", and `proc free` doesn't call it free.

## What keeps a folder or mount busy

`umount` says "target is busy", or `rm` says "Device or resource busy". `proc for <dir> --recursive` finds every process using anything below the folder: a file open three folders down, a process working in it, or a program running from it.

```text
$ proc for ~/code/my-app -r
✓ Found 2 processes for /Users/dev/code/my-app

 PID    NAME     USER  CPU%     MEM  UPTIME  COMMAND
 45204  python3  dev    0.0  27.8MB      6s  python3 -m http.server 4799 --bi…
 45205  python3  dev    0.0  27.6MB      6s  python3 -m http.server 4800 --bi…

  Listening:
    → :4799 (TCP on 127.0.0.1)  python3 [PID 45204]
    → :4800 (TCP on 0.0.0.0)  python3 [PID 45205]
```

[umount: target is busy](/posts/device-or-resource-busy-target-is-busy/) walks through the rest of that error.

## Help where you look for it

Every command's `--help` now ends with examples, and with its exit codes where the exit code is the answer:

```text
$ proc free --help
...
Examples:
  proc free :3000            Stop what holds port 3000, check it's free
  proc free :3000 --dry-run  What it would stop

Exit codes:
  0  Every port is free (or already was), or the dry run listed its holders
  1  A port stayed in use
  3  A port another user's process holds
  4  Nothing was done: a target that isn't a port, a wrong argument,
     or no --yes where nobody can be asked (--json, no terminal)
```

Each command has its own man page, so `man proc-kill` works. The packages that install man pages install all 20, and `proc manpage --dir <dir>` writes them anywhere else.

## Saying why

- **When the system refuses.** Killing another user's process used to fail with `Failed to kill process 123`. It now passes on the system's reason, `EPERM: Operation not permitted`, and on Windows `taskkill`'s (`Access is denied`).
- **When a name matches your own shell.** proc-cli never acts on the shell or agent it runs under, but it used to skip them without a word. Now `proc by zsh` lists your own zsh too, and says `ℹ Includes zsh (PID 81340), which runs this proc`. `kill` and `stop` still leave it out, and name it: `⚠ Left out: zsh (PID 81340), which runs this proc`.
- **When a name is only in command lines.** `proc kill mcp-server` finds no process named that, but some ran with it in their command line. Every command now gives the same answer, with the count and the `--cmd` to match them, instead of four different ones.

## More places to install

- **FreeBSD and NetBSD,** with a release binary for each and NetBSD's pkgsrc (`sysutils/proc-cli`). A FreeBSD port is submitted and waiting for review.
- **Debian and Ubuntu:** a signed apt repository at [proc-cli.com/apt](/apt/), an Ubuntu PPA, and `.deb` files on each release.
- **Fedora, RHEL and Amazon Linux:** `dnf copr enable yazeed/proc-cli`, and `.rpm` files on each release.
- **pip:** `pip install proc-cli` (or `pipx` or `uv tool install`), a wheel holding the release binary.
- **Nix:** nixpkgs has proc-cli, so `nix profile install nixpkgs#proc-cli` works, and NixOS has it.
- **Windows:** a winget package is submitted and waiting for review.

The [install page](/install) has the command for each.

## What a script has to change

For JSON keys, `reason` and the exit codes, 2.x only adds, so only the statuses below can change what a script sees. Three things are worth knowing:

- **New names beside old ones.** 2.3.0 named counts and durations the same way in every command, so `info`'s `found_count` is also `count`, `wait`'s `elapsed_seconds` is also `elapsed_secs`, and `unstick`'s `recovered` is also `recovered_count`. The old names still work in 2.x and go in 3.0.0. The [JSON reference](https://github.com/yazeed/proc-cli/blob/main/skills/proc-cli/reference.md) lists each one.
- **Three new statuses.** `idle`, `starting` and `disk_wait` used to read `unknown`. A script that matched `"unknown"` for those processes now sees the real status.
- **More in each process.** A process's JSON now names its parent, counts its children, and gives its CPU time and open files, and `tree`, `why`, `wait` and `unstick` return the whole process object.

## Upgrading

```bash
brew upgrade proc            # Homebrew
npm install -g proc-cli      # npm (or bun)
pip install --upgrade proc-cli
scoop update proc            # Scoop
```

`apt upgrade`, `dnf upgrade` and Nix update it as they update everything else, and the full history is in the [changelog](/changelog).
