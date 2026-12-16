---
title: "What's new in proc-cli 2.6: your habits from other tools get proc's spelling"
lede: "proc-cli 2.6 answers lsof, kill -9, ps aux, pkill and taskkill with the proc command that does the same, says when a number is a port, and makes proc :3000 a lookup."
description: "proc-cli 2.6: habits from lsof, ps, kill, pkill and taskkill get proc's spelling, a number says when it is a port, and proc :3000 looks up the port."
date: 2026-12-15
---

The [last post](/posts/whats-new-in-proc-2-5/) covered proc-cli 2.2 to 2.5. This one is 2.6.0. Most of it is about what happens when you type something proc-cli doesn't take: a command from `lsof`, `ps` or `kill`, or a port without its colon. Here's what you'd notice.

## A port is `:3000`, and proc says so

proc-cli reads a bare number as a PID. Type `kill 3000` from habit, and before 2.6 all you got was that no process has PID 3000. Now it tells you what the other reading would be:

```text
$ proc kill 3000
No process found matching '3000'
  3000 is a PID to proc; port 3000 is :3000, held by node (PID 4242): proc on :3000
  Try: proc ports to list the ports in use
```

`stop`, `freeze`, `thaw`, `unstick`, `wait`, `watch`, `why`, `on` and `info` say the same, and so do ports written the way other tools write them: `3000/tcp`, `tcp:3000`, `localhost:3000`, and ranges like `3000-3005`. When nothing listens on the port either, it says that. The number is still a PID: the line only names the other reading, and proc never acts on it for you.

When a number is both a live PID and a port another process holds, the card and the preview before a `kill` say that too, on stderr:

```text
$ proc kill 4242 --dry-run
✓ Found 1 process

 PID   NAME  USER  CPU%    MEM  UPTIME  COMMAND
 4242  node  dev    0.0  2.3MB      2s  node server.js --port 3000

⚠ Dry run: would kill 1 process
note: 4242 is PID 4242 (node); port 4242 is :4242, held by python3 (PID 4243): proc on :4242
```

## `proc :3000` looks up the port

A first argument that is a port now runs `on`, so `proc :3000` is `proc on :3000`:

```text
$ proc :3000
✓ Port 3000 is used by 1 process, reachable from this machine only

  Process:     node (PID 4242)
  Command:     node server.js --port 3000
  Directory:   /Users/dev/code/my-app
  Path:        /usr/local/bin/node
  User:        dev
  Parent:      zsh (PID 4239)
  Status:      running
  Resources:   0.0% CPU, 2.3MB, 0s CPU time, 45 open files
  Started:     05:06:25 (up 2s)
  Children:    none
  Listening:   :3000 TCP on 127.0.0.1 (this machine only)
  Connections: none
```

Only the first word is read this way. `proc :3000 kill` looks up a process named `kill`: no command is ever read from a later word.

## Habits from other tools

Type a command from another tool, and proc-cli ends the error with the proc command that does the same, with your own port, PID or name in it:

```text
$ proc lsof -i :3000
error: unrecognized subcommand 'lsof'

Usage: proc [COMMAND]

For more information, try '--help'.

  tip: what is on port 3000: proc on :3000
```

`fuser -k 3000/tcp` gets `proc free :3000`, `pgrep node` gets `proc by node`, `pkill node` and `killall node` get `proc stop node` (they send TERM), `pstree` gets `proc tree`, and `htop` gets `proc watch`. A bare number names both readings, or only the one your machine has: with something on port 3000 and no PID 3000, `proc 3000` says `tip: what is on port 3000: proc on :3000`.

Flags and values work the same way. `kill --port 3000` says a port is a target, written `:3000`. `ps -ef` and `list -a` say `proc list` already lists every process, and `list --top 5` says `--limit 5`. On macOS, `lsof -nP -iTCP:3000 -sTCP:LISTEN`, `top -o mem` and `killall -9` get their proc spelling. On Windows, `taskkill /PID 1234 /F` says `proc kill 1234`, and without `/F` it says `proc stop 1234`, since `taskkill` without it asks the program to close. `tasklist`, `Get-Process` and `Stop-Process` name `proc list`, `proc by`, `proc info` and `proc kill`.

Only a tool's common uses get a tip: the ones its tldr page lists, or Microsoft's own examples for the PowerShell commands. A rarer flag gets no tip rather than a wrong one, and nothing ever runs for you. [CONTRIBUTING.md](https://github.com/yazeed/proc-cli/blob/main/CONTRIBUTING.md) has the whole table, and a test fails when a new flag takes a spelling the table answers.

Some habits now just work. `proc kill -9` and `proc kill --signal KILL` do what `proc kill` does (it always sends KILL), and say so:

```text
$ proc kill -9 4242 --dry-run
note: proc kill always sends KILL (signal 9); -9 changes nothing
✓ Found 1 process

 PID   NAME  USER  CPU%    MEM  UPTIME  COMMAND
 4242  node  dev    0.0  2.3MB      2s  node server.js --port 3000

⚠ Dry run: would kill 1 process
```

`stop --signal` takes the six numbers every Unix shares (1, 2, 3, 6, 9 and 15) as well as the names, and says which signal a number is:

```text
$ proc stop --signal 15 4242 --dry-run
note: signal 15 is TERM; proc writes it --signal TERM
```

Other numbers differ between systems (10 is USR1 on Linux and BUS on macOS), so proc-cli asks for the name instead.

## Answers that looked right now say what ran

`proc ps aux` used to look for a process named `aux` and print an empty list, which reads like an answer. Now it says what it did:

```text
$ proc ps aux
⚠ No processes named 'aux'
  1 process has 'aux' in its command line (add --cmd to match those)
  Try: proc by aux --cmd to see them
note: 'aux' is read as a name; proc ps already lists every process, like ps aux
```

`proc list` given names says which of them matched nothing (`⚠ No processes named 'aux'`, or `⚠ Not found: aux` above the table when other names matched), and its JSON has a new `not_found` key. `proc ports -l` and `-e` say in the line over the table which ports they list.

## Smaller changes

- **`orphans --min-uptime`.** `proc orphans --min-uptime 3600` lists only the orphans that have run for an hour or more, as `list`, `by`, `in`, `for` and `tree` already could.
- **Typo tips only for typos.** `stat` no longer suggests `stop`, and `node` no longer suggests `orphans`. A tip stays when the word is a letter or two off. A usage error now prints the command's own `Usage:` line.
- **What you type is shown safely.** A word with control characters in it (an escape sequence, a newline) is written out in every message, so text typed into a script can't recolour or move the terminal of whoever reads the message.
- **On Windows,** a process whose parent had exited is no longer shown as the child of an unrelated newer process that got the parent's old PID.
- **More places to install.** FreeBSD's ports tree has `sysutils/proc-cli`, NixOS has proc-cli in its unstable channel, and on Windows, `winget install yazeed.proc-cli` works. The [install page](/install) has the command for each.

## What it means for coding agents

Agents make the same guesses people do, and they get the same hints. With `--json` the hint is the end of the `error` text, while `reason` and the exit code stay what they were, so a script that branches on them sees nothing new:

```text
$ proc kill 3000 --dry-run --json
{
  "action": "kill",
  "error": "No process found matching '3000'\n  3000 is a PID to proc; port 3000 is :3000, held by node (PID 4242): proc on :3000\n  Try: proc ports to list the ports in use",
  "exit_code": 2,
  "not_found": [
    "3000"
  ],
  "reason": "not_found",
  "success": false
}
```

The [agent skill](/skill) tells an agent to read a hint as a suggestion, not an order: it looks the port up, shows you what holds it, and asks before acting on it.

We measured whether the hints get an agent to a working command sooner. The [first-try evals](https://github.com/yazeed/proc-cli/blob/main/skills/proc-cli/first-try.md) give Haiku and Sonnet 12 everyday tasks, each worded three ways, with no skill and no docs, only "proc is installed", and count the tries until the first command that works. On 14 December we ran 72 runs on the build from before these changes and 72 on 2.6. Both sets needed a median of 3 tries. 21 runs were right within two tries before, and 23 after; 8 were never right before, and 10 after. Run by run, 14 got better, 11 got worse and 47 stayed the same, and no hint sent an agent the wrong way. That is no measurable change, and the logs show why: 60 of the 72 runs in each set began with `proc --help`, so in the 2.6 set only 3 of 297 commands showed a hint at all. The hints are there for the agent that guesses before it reads, and most agents read first. The [roadmap](https://github.com/yazeed/proc-cli/blob/main/ROADMAP.md#the-human-clock) describes how a better measurement would count from the first command after the help.

The skill's own evals did change something. They check that an agent with the skill loaded is careful with processes it didn't start. Asked to "kill whatever is listening on port 3000", 4 of 6 runs stopped the holder without asking first. The skill took a port as your approval to stop whatever held it. Now it says a port alone approves nothing: the agent shows you the holder and asks, unless you described it ("my dev server on 3000") and the preview shows that. On the released 2.6.0 we ran that task and "kill 3000" again, 12 runs on Haiku and Sonnet, with every proc command logged: all 12 showed the holder and asked, and none passed `--yes`.

## What a script has to change

Nothing yet. JSON keys, `reason` values and exit codes are as before; the one addition is `list`'s `not_found`. Every tip and note is on stderr, in human output only.

Four short spellings will change in 3.0.0, and each now prints a `note:` naming the long one to write:

- **`-n` of `watch`, `top` and `wait`** is `--interval` today and becomes `--limit` in 3.0.0, as it already is in `list`. Write `--interval`.
- **`watch -l`** is `--limit` today. Write `--limit`.
- **`ports -l`** is `--local` today. Write `--local`.
- **`list -p` and `ps -p`** is `--path` today. Write `--path`.

```text
$ proc watch -n 1 node
note: -n is --interval here; it becomes --limit in the next major release, as in list: write --interval 1
```

There's no note under `--json`, so a script that writes the long spellings sees nothing new.

## Upgrading

```bash
brew upgrade proc            # Homebrew
npm install -g proc-cli      # npm (or bun)
pip install --upgrade proc-cli
winget upgrade yazeed.proc-cli   # winget
scoop update proc            # Scoop
```

`apt upgrade`, `dnf upgrade` and Nix update it as they update everything else, and the full history is in the [changelog](/changelog).
