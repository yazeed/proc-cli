---
title: "SIGINT vs SIGTERM vs SIGKILL: what each signal asks a process to do"
lede: "SIGINT is Ctrl+C, SIGTERM is a request to exit, and SIGKILL ends a process on the spot. What a program can do with each, why Python cleans up after one and not the other, what exit codes 130, 143 and 137 mean, and which to send."
description: "SIGINT is Ctrl+C, SIGTERM asks a process to exit, SIGKILL ends it at once. What a program can do with each, exit codes 130, 143 and 137, and which to send."
date: 2026-12-07
---

There are three usual ways to end a process from the outside, and they're not three strengths of the same thing. They differ in who sends them, whether the program gets a say, and what's left behind when it's gone.

## The short answer

| Signal | Number | Usually sent by | Can the program catch it? | Exit status in a shell |
|--------|--------|-----------------|---------------------------|------------------------|
| SIGINT | 2 | Ctrl+C in a terminal | Yes | 130 |
| SIGTERM | 15 | `kill` with no option, `docker stop`, `systemctl stop`, Kubernetes | Yes | 143 |
| SIGKILL | 9 | `kill -9`, and everything above once its wait runs out | No | 137 |

Send SIGTERM (or press Ctrl+C), give the program a few seconds, and send SIGKILL only if it's still running.

## SIGINT: someone pressed Ctrl+C

Ctrl+C doesn't go to one process. The terminal sends SIGINT to the whole foreground process group: the command you ran and everything it started in that group. A program reads it as "the person at the keyboard wants this to stop", and most stop. Shells catch it to stop the current command and keep running themselves.

One catch in scripts: a job a script starts in the background with `&` ignores SIGINT, because bash sets it that way when job control is off (the bash manual says so under "Signals"). `kill -INT` on such a job does nothing. Send SIGTERM instead, or put `set -m` at the top of the script.

## SIGTERM: please exit

SIGTERM is what `kill`, `pkill` and `killall` send when you don't name a signal. A program can catch it, finish what it's doing, save its state, and exit. That's the point of it.

But a program has to ask for that. If it never set up a handler, the default action for SIGTERM is to end the process immediately, which skips any cleanup code it has.

## The difference you can actually see: Python's `finally`

Here's a script with cleanup in a `finally` block:

```python
import time
try:
    print("working...", flush=True)
    time.sleep(60)
finally:
    print("cleanup ran", flush=True)
```

Start it, send each signal, and look at what it printed and how it exited:

| Sent | What it printed | Exit status |
|------|-----------------|-------------|
| SIGINT | `working...`, `cleanup ran`, then a `KeyboardInterrupt` traceback | 130 |
| SIGTERM | `working...` | 143 |
| SIGKILL | `working...` | 137 |

Python turns SIGINT into a `KeyboardInterrupt` exception, so `finally` blocks and `with` statements run on the way out. It does nothing special for SIGTERM, so the default action ends the script before `finally` gets a chance. To clean up on SIGTERM too, turn it into an exit:

```python
import signal, sys
signal.signal(signal.SIGTERM, lambda signum, frame: sys.exit(0))
```

`sys.exit` raises an exception as well, so with that one line the same script prints `cleanup ran` on SIGTERM and exits 0. This matters most in containers: `docker stop` and Kubernetes send SIGTERM, not SIGINT.

## SIGKILL: no say at all

The kernel handles SIGKILL itself. The program never sees it, so it can't catch it, block it or ignore it, and nothing of the program's runs afterwards: no `finally`, no flushing buffered writes, no removing its lock file or temp files.

Two things SIGKILL still can't do:

- **End a zombie.** A zombie has already exited; it's waiting for its parent to collect its exit status, so there's nothing left to kill. See [zombies, orphans and stuck processes](/posts/zombie-orphan-stuck-processes-guide/).
- **End a process stuck in the kernel right away.** A process waiting on a disk or network mount (`D` in `ps`) takes the signal when that wait ends.

## Exit codes 130, 143 and 137

When a signal ends a process, the shell reports its exit status as 128 plus the signal's number:

- **130** = 128 + 2, SIGINT
- **143** = 128 + 15, SIGTERM
- **137** = 128 + 9, SIGKILL

```bash
sleep 60 &
kill $!          # SIGTERM
wait $!; echo $?
# 143
```

That's why a container that ran out of memory shows exit code 137: the kernel's out-of-memory killer ends processes with SIGKILL.

## A signal reaches one process, not its children

`kill 12345` sends SIGTERM to process 12345 only. If it started workers, they keep running after it's gone, and if one of them holds a port, the port stays taken. To signal the whole process group, the way Ctrl+C does, put a minus sign before the group's ID:

```bash
kill -TERM -- -12345   # every process in group 12345
```

How to find the children and end them with the parent is in [kill a process and its children](/posts/kill-process-linux/#kill-a-process-and-its-children).

## Who sends what, and how long they wait

| What you run | First signal | Then | After |
|--------------|--------------|------|-------|
| Ctrl+C | SIGINT | | |
| `kill 12345` | SIGTERM | | |
| `kill -9 12345` | SIGKILL | | |
| `docker stop` | SIGTERM (or the image's `STOPSIGNAL`) | SIGKILL | 10 seconds for Linux containers |
| `systemctl stop` | SIGTERM, to every process in the service | SIGKILL | `TimeoutStopSec=`, 90 seconds unless changed |
| Kubernetes, deleting a pod | SIGTERM | SIGKILL | `terminationGracePeriodSeconds`, 30 by default |
| `proc stop` | SIGTERM (or `--signal`) | SIGKILL | `--timeout`, 10 seconds by default |
| `proc kill` | SIGKILL | | |

If a service always takes the full wait to stop, something in it caught or ignored SIGTERM and didn't exit in time, so every stop ends in SIGKILL, with no cleanup.

## Which one to send

- **You're at its terminal:** Ctrl+C.
- **From anywhere else:** SIGTERM, then wait a few seconds.
- **It only cleans up on Ctrl+C** (a Python script without a SIGTERM handler, for example): SIGINT, with `kill -INT`.
- **Still running after that:** SIGKILL.

The [Unix signals reference](/posts/unix-signals-complete-reference/) covers the other signals (SIGHUP, SIGQUIT, SIGSTOP and the rest), and [kill vs pkill vs killall](/posts/kill-vs-pkill-vs-killall/) covers choosing what to send them to.

## With proc-cli

[proc-cli](https://github.com/yazeed/proc-cli) does the SIGTERM-then-SIGKILL sequence in one command, by port, PID or name, and shows you what it's about to stop before it asks:

```text
$ proc stop :4799 --dry-run
✓ Found 1 process

 PID    NAME     USER  CPU%     MEM  UPTIME  COMMAND
 52086  python3  dev    0.0  25.0MB      2s  python3 -m http.server 4799 --bind 127.0.0.1

⚠ Dry run: would stop 1 process
```

```bash
# SIGTERM, then SIGKILL for anything still running 10 seconds later
proc stop :4799

# send SIGINT first instead, so a Python script runs its cleanup
proc stop 12345 --signal INT

# wait 30 seconds before SIGKILL, not 10
proc stop :4799 --timeout 30

# SIGKILL straight away, after asking
proc kill :4799
```

`--signal INT` on the script above prints `cleanup ran`, where a plain `proc stop` doesn't. `proc stop` signals the processes you name and not their children, like `kill`; [`proc free`](/commands/free) checks that the port is actually free afterwards.

## Install

```bash
# Homebrew
brew install yazeed/proc/proc

# npm or bun
npm install -g proc-cli
```

The [install page](/install) lists every other way.
