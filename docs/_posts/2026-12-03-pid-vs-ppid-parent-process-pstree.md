---
title: "PID vs PPID: find a process's parent and see the process tree"
lede: "What PID and PPID mean, how to find a process's parent on Linux and macOS (ps, $PPID, /proc, getppid), how to see the whole process tree with pstree, and why a PPID of 1 means the parent is gone."
description: "PID is a process's own ID; PPID is the ID of the process that started it. See both with ps, the tree with pstree, and what a PPID of 1 means."
date: 2026-12-03
last_modified_at: 2026-12-30
---

A process's **PID** is its own ID number, and its **PPID** (parent process ID) is the PID of the process that started it. Between them they answer the question you usually have when something unexpected is running: what started this?

## The short answer

- **PID** (process ID) is the process's own number. **PPID** (parent process ID) is the PID of the process that started it.
- To see both: `ps -o pid,ppid,comm -p 12345`.
- To see the whole tree: `pstree -p` on Linux, or `brew install pstree` first on a Mac.
- A PPID of **1** means the original parent has exited, and the system's first process adopted it.

## PID and PPID

When a program starts another one, the new process gets a PID of its own, and its PPID is set to the PID of the program that started it. Your shell is the parent of every command you type; a terminal app is the parent of your shell; a dev server is often the parent of the workers it spawns.

So the PPIDs link every process into one tree. At the top is PID 1: `systemd` (or another init) on Linux, `launchd` on macOS. PID 1 itself has a PPID of 0.

```text
launchd (1)
└── Terminal (812)
    └── zsh (4121)
        └── node (5230)
```

## Find a process's parent

`ps` prints any column you ask for, on Linux and macOS alike:

```bash
# PID, PPID and name of one process
ps -o pid,ppid,comm -p 12345

# only the PPID, nothing else (handy in scripts)
ps -o ppid= -p 12345

# every process, with its PPID column
ps -ef
```

Then look the PPID up the same way to get the parent's name, and repeat to walk further up.

Some shortcuts:

- **Your own shell:** `echo $$` prints the shell's PID and `echo $PPID` prints its parent's, in bash and zsh.
- **Linux only:** the kernel keeps it in `/proc`: `grep PPid /proc/12345/status`.
- **In code:** `getppid()` in C, `os.getppid()` in Python, `process.ppid` in Node.js.

## See the whole tree with pstree

Walking up by hand gets old. `pstree` draws the tree in one go.

```bash
# the whole tree, with PIDs
pstree -p

# only the branch from PID 1 down to one process: its parents
pstree -sp 12345
```

On Linux, `pstree` comes with the `psmisc` package (`sudo apt install psmisc` if it's missing), and `ps axjf` draws a similar tree with nothing to install. macOS doesn't ship `pstree`: `brew install pstree` adds one, with different options (`pstree -p 12345` shows only the branches that contain that process).

## When the PPID is 1

A parent can exit before its children. The children keep running, and the kernel hands them to PID 1, so their PPID becomes 1. They're called **orphans**. On Linux, a process can also ask to adopt the orphans below it (a "subreaper"), and the user's `systemd` does: an orphan started under it gets that `systemd` as its parent instead of PID 1.

An orphan isn't a problem in itself: daemons and background jobs are orphans on purpose. But it's also what a forgotten process looks like, for example a dev server whose terminal was closed, or a tool an editor started and never stopped. The [zombies, orphans and stuck processes](/posts/zombie-orphan-stuck-processes-guide/) guide covers how to tell them apart and when to clean them up.

## Why the parent matters

- **It tells you what started something you didn't expect**: a cron job, an editor's extension, a forgotten `tmux` session.
- **It can bring the process back.** If a supervisor (`systemd`, `launchd`, `pm2`, a shell loop) is the parent, killing the child just makes it start a new one. Stop the parent, or the service, instead.
- **Killing a parent doesn't kill its children.** They're reparented and keep running. To stop a process with everything it started, see [kill a process and its children](/posts/kill-process-linux/#kill-a-process-and-its-children).

## With proc-cli

[proc-cli](https://github.com/yazeed/proc-cli) shows the same tree, the same way on macOS, Linux and Windows, with no extra install:

```bash
# the tree under a process, or under whatever is on port 3000
proc tree 12345
proc tree :3000

# the chain of parents above it, up to PID 1
proc tree :3000 --ancestors

# the same chain, with how long each parent has been running
proc why :3000
```

`proc why` puts each parent's uptime next to it, so a long-lived parent, like a `tmux` session started two days ago, stands out. `proc info 12345` names the parent on its `Parent:` line.

## Install

```bash
# Homebrew
brew install yazeed/proc/proc

# npm or bun
npm install -g proc-cli
```

The [install page](/install) lists every other way.
