---
layout: page
title: Messages
lede: "What each warning and error proc-cli prints means, and what to do about it."
description: "What each proc-cli warning and error means, its exit code and what to do: no process found, permission denied, port still in use, confirmation needed."
permalink: /commands/messages
---

A line that starts with `⚠` is a warning: the command still ran. An error ends the command, and the exit code says what kind it is. With `--json` the same error is a JSON document, and its `reason` is the word to branch on ([Scripting and exit codes](/commands#exit-codes)).

## Nothing matched (exit 2)

#### `No process found matching '1234'`

No process has that PID or name, or it exited before proc-cli looked. Run `proc list` to see what is running. A name has to be the whole process name: `node` doesn't match `node-server` or `Claude Helper`.

#### `3000 is a PID to proc; port 3000 is :3000, held by node (PID 4242): proc on :3000`

A number, a port spelled as another tool does (`3000/tcp`, `tcp:3000`, `localhost:3000`) or a range (`3000-3005`) matched no process, and it could be a port. To proc a number is a PID, so it looked for PID 3000 and found none; this line says what the other reading would be, and who holds it. proc only says it: nothing was selected, the exit code is still 2, and `proc on :3000` shows the holder before you act on it. When the port is empty the line reads `port 3000 would be :3000, and nothing listens on it either`; when a process proc can't see holds it, `in use by a process proc can't see`. `proc free 3000` says the same thing as an error (`proc free takes ports, written :3000: proc free :3000`), exit 4, because `free` takes ports only. The hint comes under `No process found matching` (or `Not found:`), before any line about command lines, in that order everywhere.

#### `3 processes have 'serve' in their command line (add --cmd to match those)`

No process is named `serve`, but three have it in their command line, such as `python -m http.server`. Every command that takes a name says it the same way, under `No process found matching 'serve'` and above `Try: proc by serve --cmd to see them`, which lists them without touching them. Add `--cmd` to match those, with `--dry-run` first: a word in a command line matches far more than a name does.

#### `No process found matching '1234' (ruled out by --by node)`

A process holds PID 1234, but it isn't the one the guard describes: its name isn't `node` (or, with `--in` or `--start-time`, its directory or start time differ). Usually the process you meant has exited and the system gave its PID to a new one. Check with `proc info 1234` before you act on it.

#### `No process listening on port 3000`

Nothing listens on that port: it is free. `proc ports` lists the ports in use.

#### `sshd (PID 1329) matches 'sshd', but proc runs under it, so it's left out`

The only processes the name matched are ones proc-cli itself runs under: your shell, your terminal or the agent that ran `proc`. proc-cli won't stop the program that is running it. Target it by PID if you really mean it.

#### `Process 1234 is no longer running`

It exited between the moment proc-cli found it and the moment proc-cli acted on it. There is nothing left to do.

## Permission (exit 3)

#### `Port 80 is in use, but proc can't see which process holds it: it belongs to another user`

Something listens on the port, but another user owns it (root's nginx, for example), and only root can see which process that is. The port is taken, not free. `sudo proc on :80` names the holder.

#### `proc can't tell whether port 22 is in use: this system hides other users' sockets (security.bsd.see_other_uids=0)`

On FreeBSD and NetBSD set to hide other users' sockets, a port another user holds is invisible, so proc-cli can't say whether it is free. `sudo` sees every socket.

#### `proc can't see which processes have files open: this system shows them only to root (on FreeBSD, security.bsd.unprivileged_proc_debug=0, or a jail without allow.unprivileged_proc_debug)`

`proc for` asks `fstat` which processes have the file open, and on a FreeBSD or NetBSD system set to show open files only to root, `fstat` sees no process but itself for anyone else, not even your own processes. proc-cli can't tell whether something holds the file, so it says so rather than reporting that nothing does. `sudo` sees them.

#### `Permission denied for PID 42`

The system refused proc-cli a read it needed (the PID reads `0` when the refusal wasn't about one process). Run the command with `sudo` only once you've checked the process is one you mean to touch.

## Partly done (exit 1)

#### `✗ Failed to kill 1 process` with `→ launchd [PID 1]: Signal failed: EPERM: Operation not permitted`

The system refused the signal, and the line ends with its reason. `EPERM: Operation not permitted` means another user (or the system) owns the process; on Windows the reason reads `Access is denied`. The other processes in the list were handled. Make sure the failed one is really yours before you try again with `sudo`.

#### `Port 3000 still in use (may be in TIME_WAIT)`

`free` stopped the holders, but the port wasn't free within `--wait` seconds (default 10): a child process inherited the socket, or a supervisor restarted the server. `proc why :3000` shows who holds it now.

#### `Operation timed out: after 60s — 1 still running: node [1234]`

`wait --timeout` ran out with the process still running. Nothing was done to it.

#### `System error: …`

The system gave an error proc-cli couldn't work around, such as an unreadable process table. Try again; if it keeps happening, report it with the full message.

## Nothing was done (exit 4)

#### `kill asks before changing processes, and there's no terminal to ask in; pass --yes (or --dry-run to preview)`

A command that changes processes ran where nobody could answer its question (in a script, or with stdin redirected). Preview with `--dry-run`, then add `--yes` once you know what it will touch. With `--json` the message reads `kill changes processes, so it needs --yes, with --json too` and the document lists the processes in `processes`.

#### `error: invalid value '2h' for '--min-uptime <MIN_UPTIME>': whole seconds only: write 7200 for 2h`

A value in the wrong form, and the message says what to write instead. `--timeout`, `--wait`, `--min-uptime`, `--start-time` and `wait --interval` take whole seconds: `7200`, not `2h` or `1.5`. A negative number is refused as `can't be negative`, and `--min-cpu` and `--min-mem` refuse `nan` and `inf`.

#### `Invalid input: Unknown signal: 'FOO'. Valid signals: HUP, INT, QUIT, ABRT, KILL, TERM, STOP, CONT, USR1, USR2`

`stop --signal` takes one of those names, in any case and with or without `SIG`, or one of the numbers 1, 2, 3, 6, 9 and 15 (see the next two entries).

#### `Invalid input: proc takes only the signal numbers 1, 2, 3, 6, 9 and 15; write the name: --signal USR1`

`stop --signal` was given a number from 4 to 64 other than 6, 9 and 15 (or `09`, which is not `9`). Most of those numbers mean one signal on Linux and another on macOS (10 is USR1 on Linux and BUS on macOS), so proc takes only the six every Unix shares and asks for the name of the rest: `--signal USR1` instead of `--signal 10`. Nothing is looked up and nothing is touched, with or without `--dry-run`.

#### `Invalid input: 0 is not a signal number; write the name: --signal USR1`

`stop --signal` was given `0`, or a number above 64, which no system has as a signal. The text is written with your own value. Write the name of the signal you mean.

#### `Invalid input: proc kill always sends KILL; TERM is proc stop node (or proc kill node --graceful)`

`proc kill` was given `--signal` with a signal that is not KILL. `proc kill` always sends KILL, so nothing is looked up and nothing is touched. The text is written with your own value and targets: `--signal TERM`, `SIGTERM` and `15` get `proc stop node` (or `proc kill node --graceful`), `--signal STOP` and `--signal CONT` get what `kill -s` gets: `pausing is freeze: proc freeze node (proc thaw node resumes)` and `resuming is thaw: proc thaw node`. Any other value (`HUP`, `2`, `10`, a name no signal has) gets only `proc kill always sends KILL`. No other command is named for it, because `proc stop --signal` sends KILL to a process that is still there after `--timeout`, and a process that was only to reload or pause must not end that way. `--signal KILL`, `SIGKILL` and `9` are accepted: see the note below.

#### `Invalid input: Directory not found: /path`

The directory given to `--in` or `in` doesn't exist and nothing runs in it. A directory that was deleted while processes still run in it is not an error: they are listed.

#### `error: unrecognized subcommand 'kil'` with `tip: did you mean 'kill'?`

A command proc-cli doesn't have. The tip names the closest ones, and only when what you typed is a real typo of them: `kil` gets `kill`, while `stat` gets no tip rather than `stop`, which is a different command. The `Usage:` line under a usage error is the command's own, with no flag you didn't type. `proc --help` lists every command.

#### `error: unrecognized subcommand 'lsof'` with `tip: what is on port 3000: proc on :3000`

A command from another tool (`lsof`, `fuser`, `kill-port`, `pgrep`, `pkill`, `killall`, `netstat`, `ss`, `htop`, `pstree`, `procs`, `portview`, `what`, `who`, `find`, `grep`, `show`, `pause`, `resume` and a few more), a number or a name typed alone (`proc 3000`, `proc node`), a port given to `ports` (`proc ports 3000`), or `i` with no target. The tip is proc-cli's spelling of what you meant, written with your own port, PID or name: `lsof -i :3000` gets `proc on :3000`, `kill-port 3000` gets `proc free :3000`, `pgrep node` gets `proc by node`, `htop` gets `proc watch`. `killall` and `pkill` send TERM, so they get `proc stop`, with `proc kill` named as the one that sends KILL; the signal you typed is read: `killall -9 node` gets `proc kill node`, `-STOP` gets `proc freeze node` and `-CONT` `proc thaw node`, and `killall -i node` says `proc stop` asks before it stops anything. The common macOS habits get one too, and only the ones the tool's tldr page lists: `lsof -nP -iTCP:3000 -sTCP:LISTEN` and `lsof -i tcp:3000` get `proc on :3000`, `lsof -c node` gets `proc info node`, `lsof +D .` gets `proc for . --recursive`, `lsof <file>` and `fuser <file>` get `proc for <file>`, and `pgrep -fl node` gets `proc by node --cmd`. When a number could be a PID or a port, the tip names both (`port 3000: proc on :3000; PID 3000: proc on 3000`) and takes neither: proc-cli never reads a plain number as a port. When only one of them is there (something listens on port 3000 and no process has PID 3000, or the other way round), the tip names just that one, such as `what is on port 3000: proc on :3000`. Nothing was run. A line the tip can't read (a signal proc-cli has no spelling for, such as `pkill -HUP node`, a user filter such as `pgrep -u root node`, or any flag the tip does not know, such as `netstat -nr` for the routing table, or a signal typed after `fuser -k`, which would make `proc free` the wrong answer) gets no tip, and a word that is a typo of a command (`lisst`) gets the "did you mean" above. In JSON the tip is the `Try:` line of `error`.

#### `error: unrecognized subcommand 'taskkill'` with `tip: taskkill /F is proc kill: proc kill 1234`

A Windows habit: `taskkill`, `tasklist` or the PowerShell cmdlets `Stop-Process` and `Get-Process`. The command and its switches are read without regard to case (`TASKKILL /pid 1234 /f` and `stop-process -name node` read as typed). Only what each tool's everyday examples use is read. `taskkill` reads `/PID`, `/IM`, `/F` and `/T`: with `/F` the tip is `proc kill 1234` (proc-cli asks first), without it `proc stop 1234`, because `taskkill` without `/F` asks the program to close, and with `/T` it says that proc-cli's command acts on that process only, and that `proc tree` shows its children. `tasklist` reads `/FO`: a table or list is `proc list`, and CSV is `proc list --json` (JSON, not CSV). `Stop-Process` reads `-Name`, `-Id`, a bare number, `-Force`, `-Confirm` and `-PassThru`, and is `proc kill`; `Get-Process` reads `-Name`, `-Id`, a bare name and `-IncludeUserName`, and is `proc list`, `proc by` or `proc info`. PowerShell's `kill -Name node` and `ps -Name node` name a target the same way, and `-Name`, `-NAME` and `-Id` all reach them; lowercase `-name` reaches `kill` only, because after `ps` or `list` it is read as `-n ame`, the `--limit` flag, and fails with clap's plain error. A switch or parameter outside these, a wildcard, a comma list or a line with two readings gets no tip. Nothing was run. In JSON the tip is the `Try:` line of `error`.

#### `error: unexpected argument '--port' found` with `tip: a port is a target, written :3000: proc kill :3000`

A flag or a value from another tool. The tip is proc-cli's spelling of what you meant, written with your own values: `kill --port 3000` gets `proc kill :3000`, `kill -p 3000` names both readings (PID 3000 is `3000`, port 3000 is `:3000`), `on -i :3000` says `-i` is `--in`, a directory, and that `lsof -i :3000` is `proc on :3000`, `ports -tlnp` says `proc ports` already lists listening TCP ports with their process, `list --port 3000` says there is no port filter and `proc on :3000` shows what is on the port, `kill -f node` says matching the whole command line is `--cmd`, `kill -KILL node`, `kill -s 9 node` and `stop -9 node` say what `kill` and `stop` already send, `kill -STOP 1234` and `kill -s CONT 1234` say `proc freeze 1234` and `proc thaw 1234`, `kill -s TERM 1234` says `proc stop 1234`, and `kill -s HUP 1234` gets no tip (proc kill would send KILL), `ps -ef` and `list -a` say `proc list` already lists every process, `list --sort -cpu` says `--sort cpu` already puts the biggest first, `list --sort rss` says `--sort mem` is the resident memory, `list --top 5` says `--limit 5`, `top -p 1` says `proc watch 1`, `top -o cpu` and `top -o mem` say `proc watch --sort cpu` and `--sort mem`, `ps -r` and `ps -m` say `proc ps --sort cpu` and `--sort mem`, and `ps -o ppid= -p 1234` says `proc info 1234`. A number is never read as a port: `kill --port 3000` names `:3000`, and `kill 3000` is still a PID. Nothing was run. A flag with no reading in proc (`ps -u root`, `list --user root`), a value it does not have (`list --sort time`) and a line the tip can't read (`kill --port` with no port) get clap's plain error, with no tip. In JSON the tip is the `Try:` line of `error`.

#### `error: unexpected argument 'python' found` with `tip: by takes one name; list takes several: proc list uv python`

`proc by` takes one name, and `proc list` takes several. The tip is your line with `list` in place of `by`, flags included, and only when `list` reads that line, so each flag means what it meant to `by`. Nothing was run. In JSON the tip is the last line of `error`.

#### `Not supported on this platform: …`

The system can't do it: `freeze`, `thaw`, `orphans` and `stop --signal` on Windows, which has no signals and doesn't re-parent processes.

## Warnings and notes

These don't stop the command.

#### `⚠ Not found: 99999999`

Some of the targets matched nothing; proc-cli carried on with the others. If every target is missing, it is the exit 2 error above instead.

#### `⚠ Not found: 3000` with a line about a port

The line explained under Nothing matched above (`3000 is a PID to proc; port 3000 is :3000, held by node (PID 4242): proc on :3000`), here under `⚠ Not found:` for a target that is a number or a port spelled as another tool does (`3000/tcp`, `tcp:3000`, `localhost:3000`, `3000-3005`). To proc-cli a number is a PID and a port is written `:3000`, so `3000` matched no process, and the line says what the port reading would be and who holds that port: `proc on :3000` shows it. When nothing listens there it says so (`port 3000 would be :3000, and nothing listens on it either`), and for a port in use by a process proc-cli can't see it says that instead. The line only describes; the target is still a PID, and nothing was stopped.

#### `⚠ Left out: zsh (PID 81340), which runs this proc`

A command that changes processes matched the shell, terminal or agent that runs `proc`, and skipped it, so `proc kill zsh` can't end the shell you typed it in. The other matches are handled.

#### `ℹ Includes zsh (PID 81340), which runs this proc`

A command that only reads listed a process proc-cli runs under. It is in the list; this line tells you which one it is.

#### `✓ Found 10 ports listening on this machine only (--local)`

`proc ports --local` (`-l`) and `proc ports --exposed` (`-e`) say in the line over the table which ports they list: `ports listening on this machine only (--local)` or `ports listening and reachable from other machines (--exposed)`. `-l` means other things in other tools (`ls -l` is a long listing), and here it is `--local`, so the line says what the flag chose. With none of the two the line is `✓ Found 10 listening ports`, and when nothing is left it is `⚠ No ports listening on this machine only (--local)` (or the `--exposed` words). Both flags together list nothing, since a port is one or the other, and the line says `--local`. The JSON has no such line and is the same with and without the flags.

#### `⚠ 2 ports in use by other users' processes, which proc can't see: 22, 80 (run with sudo to see them)`

`ports` lists only the listeners it can trace to a process. These ports are taken by other users' processes; `sudo proc ports` lists them in full.

#### `Try: sudo proc info 1 to see the rest`

Under a card (`on`, `info`, `why`, `for`): the system showed proc-cli this process only in part. On macOS another user's process, root's `launchd` among them, gives a normal user its name, path and children and little else. `sudo` reads the rest.

#### `⚠ No processes found`

A search found nothing: `list`, or `in` (`⚠ No processes found in /path`; `list --path /usr/lib` says `⚠ No processes found with an executable under /usr/lib`). That is an answer, so the exit code is 0, as it is for `✓ No stuck processes found` and `✓ No orphaned processes found`. When `list` or `watch` was given a name that some command lines have, the lines under it say how many and the command that shows them, as the exit 2 error does.

#### `⚠ No processes named 'aux'`

`list` was given names and none of them is the name of a process. It says which (`'a', 'b'` for several), and the exit code is 0 as for any empty list. `proc list aux --json` has `count: 0` and `"not_found": ["aux"]`. The lines about command lines come under it, as under `⚠ No processes found`. If some names matched, the table is printed and the ones that didn't are named above it as `⚠ Not found: aux`.

#### `note: 'aux' is read as a name; proc ps already lists every process, like ps aux`

`ps aux`, `ps ax`, `ps axu`, `ps auxf` and `ps auxww` are flags in the `ps` of Unix, where they list every process. In proc-cli a word is a name, so `proc ps aux` looked for a process named `aux`, found none and said so (`⚠ No processes named 'aux'`, exit 0), and this note on stderr says why: `proc ps` and `proc list` already list every process, so leave the word out. It is said only when the name matched nothing, and it is the word you typed in the note (`proc list aux` says `proc list`). Nothing changed in what ran, and `--json` has no note: `not_found` already names the word. `proc by aux` is an error, exit 2, as for any name no process has, and has the line after the lines about command lines: `'aux' is read as a name; proc list lists every process, like ps aux`.

#### `note: -p is --path, an executable path; PID 3000 is proc info 3000`

`lsof -p 3000` and `ps -p 3000` take a PID after `-p`. In `proc list` and `proc ps`, `-p` is `--path`, a filter on the executable's path, so `proc list -p 3000` looked under a directory named `3000`, found no process (`⚠ No processes found with an executable under /home/dev/my-app/3000`, exit 0) and said what `-p` was. For a PID, `proc info 3000` shows the process. The note is not said when a path named `3000` exists, for `--path`, or in `--json`.

#### `note: proc kill always sends KILL (signal 9); -9 changes nothing`

`kill -9` is how other tools send KILL. `proc kill -9 node` is accepted and does what `proc kill node` does, which always sends KILL; the flag is hidden from `--help`. The note goes to stderr, before the targets are looked up, and never into `--json`. `--signal 9` says `note: signal 9 is KILL, which proc kill always sends`, and `--signal KILL` or `--signal SIGKILL` says `note: proc kill always sends KILL; --signal KILL changes nothing`, with the value as you typed it. Another signal is refused: see `Invalid input: proc kill always sends KILL; …`.

#### `note: signal 9 is KILL; proc writes it --signal KILL`

`proc stop node --signal 9` sends KILL, as the number says, and the note names the signal for the number you typed (`signal 2 is INT; proc writes it --signal INT`). The numbers are 1 (HUP), 2 (INT), 3 (QUIT), 6 (ABRT), 9 (KILL) and 15 (TERM), the ones every Unix shares; the note is on stderr, before the targets are looked up, and never in `--json`. A name (`--signal KILL`) says nothing. `stop` still force-kills whatever outlives `--timeout`, so `--signal 9` and `--signal 15` differ only in the first signal.

#### `note: 5000 is PID 5000 (node); port 5000 is :5000, held by ControlCenter (PID 671): proc on :5000`

To proc-cli a number is a PID, and port 5000 is written `:5000`. When `5000` found PID 5000 and another process holds port 5000, `proc on 5000` (with that one target) says so under the card, and the dry run and the `[y/N]` question of `kill`, `stop`, `freeze`, `thaw` and `unstick` say so under the list. The command acts on PID 5000 as it would without the note; `proc on :5000` shows the port, and `proc kill :5000` acts on it. The note goes to stderr, never with `--json`, and never when proc acts without asking (`--yes`; a dry run with `--yes` still shows it). A process that holds its own number as a port gets no note.

#### `Cancelled`

You answered no at the `[y/N]` question. Nothing was changed.

#### `note: comma-separated targets are deprecated …`

`proc kill 1,2` still works, but will stop working in a future major release. Write the targets as separate arguments: `proc kill 1 2`. The note goes to stderr and never into `--json`.

#### `note: -n is --interval here; it becomes --limit in the next major release …`

`proc watch 1234 -n 2` and `proc wait 1234 -n 2` set the interval, as they do today. In the next major release `-n` is `--limit` everywhere, as it already is in `list`, so write `--interval 2`. The note shows your own value, goes to stderr and never into `--json`, and the long spelling prints none.

#### `note: -l is --limit here; the next major release stops using -l for it …`

`proc watch 1234 -l 5` (also `proc top 1234 -l 5` and `proc w 1234 -l 5`) still shows at most 5 rows. In the next major release `-n` is `--limit` everywhere, as it already is in `list`, and `-l` goes, so write `--limit 5`. The note shows your own value, goes to stderr and never into `--json`, and the long spelling prints none. `wait` has no `-l`.

#### `note: -l is --local here; the next major release stops using -l for it …`

`proc ports -l` still lists only localhost ports. The next major release stops using `-l` for `--local`, so write `--local`. The note goes to stderr and never into `--json`.

#### `note: -p is --path (an executable path) here; the next major release stops using -p for it …`

`proc list -p /usr/bin` (and `proc ps -p /usr/bin`) still filters by executable path. The next major release stops using `-p` for `--path`, and a `--path` that does not exist will exit 4, as `--in` does, so write `--path`. The note goes to stderr and never into `--json`. When the value is a number and no such path exists, only the note about PIDs (`proc info 3000`) is printed, not this one.
