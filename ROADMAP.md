# Roadmap

This file is about what might come next. Nothing in it is promised. An idea ships only after it passes the feature test in [PHILOSOPHY.md](PHILOSOPHY.md), and many won't. When something ships it leaves this file: [CHANGELOG.md](CHANGELOG.md) is the history.

Each candidate lists what it would look like, how it fares against the feature test so far, and what's still open.

## Decided: the next major release

The next major release is 3.0.0, with no date set; 2.x minor releases that only add (2.6.0, 2.7.0, …) can come before it. 2.6.0 prints a deprecation note on each spelling that changes, so a script meets each one before it breaks. PHILOSOPHY.md promises that a key, its type and an exit code mean the same thing for a whole major release, which is why these changes wait for 3.0.0 and not a 2.x.

### Remove comma-separated targets

`proc kill :3000,:8080` has been deprecated since 2.0.0 in favour of separate arguments (`proc kill :3000 :8080`), and prints a notice on stderr when used (human output only, so `--json` is unaffected). The next major release removes it, so there is one spelling for several targets.

The same release removes `proc_cli::ui::process_table_budget` and `ProcessTableBudget`, deprecated since 2.3.0 (the process table no longer uses them).

It also marks `proc_cli::core::Process` `#[non_exhaustive]`, so a later field never breaks code that builds a `Process` with a struct literal again, and the enums `ProcessStatus`, `StatusFilter` and `ProcError` too, so a new status never breaks an exhaustive `match` (2.3.0 adds `idle`, `starting` and `disk_wait`). 2.3.0 adds four public fields to it (`parent_name`, `cpu_time_secs`, `open_files`, `child_count`), which is such a break in a minor release; the maintainer accepted it there because no crate depends on proc-cli (crates.io lists none) and the CHANGELOG says so. 2.4.0 does the same, with one field (`runs_proc`) and two `ProcError` variants (`PortUnseen`, `AncestorsOnly`), for the same reason.

**Open:** what a comma does once removed: an error that shows the separate-argument form, or treating the whole word as one name.

### Spellings that mean one thing

Decided with the convention for guesses; 2.6.0 prints a notice on each spelling that changes, and this release changes them:

- **`-n` is `--limit` everywhere.** Today it is `--limit` in `list`, `by`, `in`, `for` and `ports` but `--interval` in `watch` and `wait`. The interval keeps `--interval` and gets no new short letter (`-d` is `tree --depth`), and `watch`'s `-l` for its limit goes.
- **`ports -l` stops being `--local`.** Every row of `ports` is a listening port, so `-l` is then accepted as `ss`'s "listening", with a note.
- **`list -p` stops being `--path`,** and a `--path` that matches nothing and does not exist exits 4, as `--in` does.

### One set of JSON names: the shapes that change, and the old names go

2.3.0 adds the settled names beside the old ones (reference.md, "Names deprecated in 2.3.0"). The next major release finishes the job with what cannot be done without breaking a 2.x script:

- **`on` has one shape.** Today it prints four document shapes under one `action` (a port, a PID, one name, several targets), and `on :port` carries both `process` (the first holder) and `processes` (all of them). One shape for every target kind, with `processes` only.
- **"Nothing found" means one thing.** It is `success: true` and exit 0 for `list`, `in`, `stuck`, `orphans` and `free`, and an error with exit 2 for `by`, `kill` and `on`. One rule across commands.
- **`ancestry` means one thing.** It is a list of `{target_pid, target_name, depth, chain}` in `tree --ancestors` and a list of process entries with `is_target` in `why`.
- **`connections` is one object.** It is a full object with `peers` at the top of `on :port` and only counts in port rows: keep that split, or always the same object.
- **The old names are removed:** `found_count` (`info`), `initial_count`, `elapsed_seconds`, `exited[].exited_after_seconds` and `target` (`wait`; `count`, `elapsed_secs`, `exited_after_secs` and `targets` replace them) and the bare numbers of `unstick` (`found`, `recovered`, `not_stuck`, `still_stuck`, `terminated`, `failed`; `count` and `<outcome>_count` replace them). The contract test's list of deprecated names empties with them.

### Both readers, everywhere

PHILOSOPHY.md's "Easy for People, Complete for Programs" (added in 2.3.0) is the bar every command meets in this release, at 100%. An audit of every command and every shape (results, previews, prompts, receipts, errors) checks the default output answers first, in words, fits the terminal and shows everything with `-v`, and checks the JSON is stable, complete enough to decide without a second call, leaves an unknown value out instead of faking it, and carries facts, never instructions. Each gap it finds is fixed here or, where fixing it breaks a 2.x script, joins this list. The JSON-name changes above are part of it.

## Decided: after the 2.5.0 tag

### nixpkgs installs every man page

nixpkgs' `proc-cli` installs `proc.1` alone (`proc manpage > proc.1`), and its update bot changes only the version and hashes. Once the release has moved `pkg/nixpkgs/package.nix` to 2.5.0, it installs every page as the flake does (`proc manpage --dir man`, then `installManPage man/*.1`), and CI builds and tests that against 2.5.0 (before the move, CI would build 2.4.0, which has no `--dir`). The bot's 2.5.0 pull request was merged on 2026-11-26, and our own pull request brings the change to nixpkgs: [NixOS/nixpkgs#597261](https://github.com/NixOS/nixpkgs/pull/597261), opened 2026-12-03. It needs a committer to merge it. 26.11 branched on 2026-11-23, so 26.11 keeps one page unless it is backported.

### The FreeBSD port keeps our changes once it is in the tree

`update-port.sh` builds from `pkg/freebsd/` while the port waits for a committer, but from the ports tree's own port once it is committed, so a change made in `pkg/freebsd/` would then be left out of the update, as 2.5.0's man pages were from pkgsrc's (CHANGELOG, 2.5.0's "The NetBSD update carries this repository's package changes"). When the port is committed, it gets pkgsrc's rule: the update ends at this repository's files, and stops if the tree's port changed since the last update was sent.

## Decided, not yet scheduled

### A convention for guesses

"If you have to read the docs, we failed" (PHILOSOPHY.md, "Obvious") is the standard, and proc-cli misses it where people guess. Tried with 2.2.0:

- `proc kill 3000` and `proc on 3000` read 3000 as a PID and say "Try: proc list". Nothing mentions `:3000`, though freeing a port is proc-cli's main job and `kill-port 3000` is the habit people bring.
- `proc kill -9 node`, `proc stop --force node` and `proc kill --all node` stop at a parser error with no tip.
- Some tips match the spelling, not the meaning: `proc list --port 5000` suggests `--sort`, `proc kill node --signal 9` suggests `--in`, and `proc what :5000` and `proc who :5000` suggest `wait`, `watch` and `why` instead of `on`.
- `proc ps aux` takes `aux` as a name and exits 0 with "No processes found". (Since 2.5.0 it adds that a process has `aux` in its command line and suggests `--cmd`; it still reads `aux` as a name.)
- `p` is `ports` while `ps` is `list`, and `i` (`info`) sits next to `in`. `-n` is `--limit` in five commands and `--interval` in two. `list aux` exits 0 where `by aux` exits 2 (documented, but a second rule to learn).

Already right: `info :5000`, `list node`, `list --sort mem`, `free 5000` (its error names `:5000`), `help kill`, and `proc port` (did you mean `ports`).

These get fixed together, from one convention, not one error message at a time:

1. **Collect the guesses** before deciding anything: the spellings of the tools people come from (`kill`, `pkill`, `killall`, `fuser`, `lsof`, `ps`, `top`, `htop`, `netstat`, `ss`, `kill-port`), the agent evals in `skills/proc-cli/evals.md`, and first-run sessions of people who have never used proc-cli.
2. **Give every guess one of three answers.** It works, because it is a habit proc-cli can take in one meaning (proc-cli then says what it did in its own words); it teaches, with an error that names the right command and why; or it is a plain error. A guess never makes proc-cli act on a reading the user didn't type ("Explicit"): a hint can say "port 3000 is `:3000`", but `kill 3000` never kills what is on port 3000.
3. **Write the convention down** in CONTRIBUTING.md, with the table of guesses and their answers, and a test for each guess, so every new command and flag is checked against it.
4. **Change the code in one release**, with the CHANGELOG giving each guess's answer. Anything that changes what an existing spelling does (`-n`, the aliases) waits for a major release, with a deprecation notice first.

This takes in the candidates "Errors that name what you meant", "Signal words, not numbers" and "`proc :3000`" below (and "One meaning for `-n`", now decided for the next major release), and the human clock is how it is measured: time to a correct answer for someone new, before and after.

**Feature test:** obvious, explicit, and one spelling per intent with habits kept (PHILOSOPHY.md, "Easy to Remember"). **Decided (2026-11-03, moved 2026-11-10 and 2026-11-12):** the convention ships in 2.6.0 (2.4.0 went out with fixes, and 2.5.0 with what was on main), everything that only adds (tips, notes, `kill -9`, `proc :3000`). Its research is redone first, against 2.5.0: of the guesses above, re-tried on 2026-11-12, `ps aux` now names the command-line match and `proc :3000` gets clap's "did you mean 'on'?", and the rest still read as listed; the first-try evals and the list of guesses are run again before the plan is updated, and any guess a release has since answered leaves it; the changes to existing spellings are in "Spellings that mean one thing" under the next major release. A hint names proc-cli's spelling for each likely reading and reports at most one cheap read-only fact; it never runs a reading, never offers a `--yes` line, and never becomes a JSON key a script could act on.

## Candidates

### Signal words, not numbers

`-9`, `-15` and `-HUP` are notation people copy without knowing what they mean. proc-cli already takes signal names (`--signal KILL`), but rejects numbers: `proc stop 1234 --signal 9` is an error. The idea: accept the number people already type, act on it, and answer with the word (`9 is SIGKILL`), so a habit turns into knowledge.

**Feature test:** fits the domain; makes the common case effortless for people with `kill -9` in their fingers. **Open:** whether `proc kill -9 <target>` (today: "unexpected argument") should also be accepted, and how that reads next to `kill` always meaning SIGKILL.

### A verb for reloading

`proc stop nginx --signal HUP` sends HUP and then, like every `stop`, force-kills whatever is still running after `--timeout`, so it can't safely reload a config. Reloading is something people do, so it could be a verb:

```bash
proc reload nginx      # send SIGHUP, don't escalate, report who got it
```

**Feature test:** one obvious command, natural grammar (a verb that changes state). **Open:** which signal each common server reloads on, and whether `reload` should verify anything afterwards.

### Defaults that follow the risk

Every confirmation prompt defaults to no today. A prompt that always defaults to no trains people to type yes without reading. The idea: default to yes when the action can be undone (`freeze`, which `thaw` reverses) and to no when it can't (`kill`). `--json` and scripts are unaffected: they still need `--yes`.

**Feature test:** "is the safe path the short path?" (proposed below). **Open:** which commands count as recoverable (`stop` can escalate to SIGKILL).

### `proc :3000`

A bare target as a shortcut for `proc on`: the shortest possible answer to "what's on port 3000?". Today it's "unrecognized subcommand".

**Feature test:** one obvious command for the most common question. **Open:** whether a bare name or PID should work too (`proc node`), and the conflict with a process named like a future command.

### Errors that name what you meant

When a guess is wrong, the error should say the right command. A mistyped subcommand or value already gets the closest names (`proc kil` says "did you mean 'kill'?"); these don't yet:

- `proc kill 3000 --dry-run`, with no process 3000 but a listener on port 3000, could ask "did you mean :3000?".
- Flags people reach for from other tools: an agent tester typed `proc kill --name worker` and got "unexpected argument '--name' found". The error could say "to filter by name, use --by". Likewise `--port` (a target is `:3000`) and `--pid` (a PID is a plain number).

**Feature test:** obvious, explicit (proc-cli says which reading it took), and it keeps one spelling per intent. **Alternative considered:** hidden aliases (`--name` meaning `--by`). They fix the typo silently but give one flag two spellings and teach nothing, which "Easy to remember" argues against. **Open:** how far suggestions go before they become guesses, and which borrowed flags are common enough to name.

### Hog

```bash
proc hog           # resource-heavy processes
proc hog --cpu
proc hog --mem
```

A shorter `proc list --min-cpu 10 --sort cpu`. **Feature test:** fits, one command, but it adds a second spelling for something `list` already does, which goes against "one obvious spelling per intent" (PHILOSOPHY.md, "Easy to Remember"). **Open:** whether there is real demand.

### Quiet mode

```bash
proc kill :3000 -q    # errors only
proc on :3000 -q      # the PID only
```

For shell scripts and pipelines that want one value without JSON. **Feature test:** fits, obvious flag. **Open:** demand, and what each command prints in quiet mode.

### Doctor

```bash
proc doctor
```

One health check after a crash or a messy session: port conflicts, orphans, stuck processes, zombies, each with the command that fixes it. **Feature test:** fits, one command, but it aggregates existing commands rather than adding a capability. **Open:** what counts as a problem worth reporting.

### Orphans on Windows

`proc orphans` exits 4 on Windows, because an orphan there can't be told by a parent PID of 1: Windows has no PID 1 and keeps the dead parent's PID on the child. The idea: call a process an orphan when its parent PID is no longer running, or has been reused by a process that started after the child.

**Feature test:** fits the domain; keeps one command the same on every OS. **Open / risk:** normal Windows processes outlive their launcher (`explorer.exe`, services, installers, anything started through a shell that exits), so the list would be long and mostly wanted, and `--kill` could take wanted processes with it. It would need to be list-only, or limited by `--in`, before it is safe.

### UDP ports

`proc on`, `ports` and `free` only see TCP listeners. **Open:** how UDP sockets show up in each command without making TCP output noisier.

### Connection counts per listening socket

`ports` and `on <pid>` give a process listening on one port number at two addresses (`127.0.0.1` and `::1`) the same `connections` counts on both rows, because a connection is credited to a holder, not to the socket it came in on. **Open:** record each connection's local address in `src/core/connections.rs`, so counts split per (holder, local address) and summing rows no longer counts twice.

### `tree` children in start order

`tree` lists siblings by PID. PIDs wrap and get reused, so PID order isn't spawn order: on one Mac, 9-21% of adjacent siblings had the higher PID as the older process. A tree is read top to bottom as "what started what", so start time (PID as the tie-break) is the natural order.

**Feature test:** deepens proc-cli's command of its domain. **Open:** whether `tree` alone should differ from `list --sort pid`, or a `tree --sort` flag is better than changing the default (a sort flag on a hierarchy only orders siblings, which is easy to misread).

### Stop a process and everything it started

```bash
proc stop 4821 --tree          # 4821 and every process below it, as `proc tree 4821` shows them
proc kill :3000 --tree -y      # what holds the port, and everything it started
```

`kill`, `stop`, `freeze` and `thaw` act on the processes their targets name, never on those processes' children. A child outlives its parent and is adopted by PID 1, still running, still holding its port, files and memory. Measured on macOS (2026-11-12):

- `proc kill` on `npm run dev` leaves its `node` running under PID 1: SIGKILL can't be passed on, so npm never tells its child.
- `proc stop` on `npm run dev` leaves nothing, because npm passes SIGTERM on to its child. But `proc stop` on `sh -c 'a & b & wait'` leaves both children running, because `sh` doesn't. Whether `stop` cleans up depends on whether the parent passes signals on, which the person stopping it can't see. `stop` also escalates to SIGKILL after `--timeout`, which no parent can pass on.

**Who needs it.** People rarely name the problem: "kill process tree", "kill all child processes" and "kill process group" get about 10 US searches a month each. They meet its symptoms instead: a port still in use after the server was stopped (what the site's EADDRINUSE and "kill process on port" posts answer), or old servers found weeks later (the zombie post's MCP servers: launchers whose children ran for 19 days). Programs need it more, and know it: npm's `tree-kill`, which does exactly this, is downloaded about 69 million times a week (npm's count, 2026-11-12), mostly as a dependency of other tools, since it is a library rather than a command, against 2.7 million for `kill-port`. An agent that starts a server and later stops it is in the same position, and today its options are poor: `pkill -P` reaches only direct children, `kill -- -<pgid>` needs the process group and misses children that left it, and `pkill -f <pattern>` on Linux also kills the shell it runs in (measured on Ubuntu 24.04: the shell exits 143). Windows has it built in (`taskkill /T`); Linux and macOS have no single command.

**Against the feature test:**

1. *Fits the domain:* yes. Parentage is already proc-cli's subject (`tree`, `why`, `orphans`, `--parent`), and stopping processes is its main job. Stopping a service's tree is still not service management: proc-cli stops what is running now, and doesn't restart, supervise or know about units.
2. *One obvious command:* `--tree`, because `proc tree <target>` already shows exactly the set it would act on, so the preview is a command people know. Not `--recursive` (`for -r` means "below a directory" from 2.5.0) and not `--children` (it reaches grandchildren).
3. *Common case effortless:* the common case stays flag-free and unchanged. `--tree` is for the cases above, where a flag is right. A cheaper first step serves the common case directly: when a stopped process leaves children running, say so in the receipt ("2 processes it started are still running: `proc stop 4821 --tree`") and add the count to the JSON (each process already carries `child_count`). That alone turns a silent leftover into a visible one.
4. *Explicit:* the preview and the confirmation list every process in the tree, drawn as `tree` draws it, with the count. `--json` without `--yes` exits 4 with that list, as today. Never the default.
5. *Deepens the domain:* yes. It is the difference between stopping a process and stopping the work it was doing.
6. *Conventions:* a flag that refines a verb (PHILOSOPHY.md, "Semantic"). Every target kind works, and several targets' trees are merged, deduplicated by PID. proc-cli and the processes it runs under are left out of every tree, as 2.4.0 leaves them out of names, so `proc stop <my terminal> --tree` can't end the shell that ran it.
7. *Both readers:* people get the tree in the preview and a receipt that says how many were stopped. Programs get every process in `processes` with its outcome, and each descendant names the target whose tree it came from (a key such as `tree_of`, to be settled with the JSON naming rules).

**What makes it hard, and must be decided first:**

- **PID reuse and late children.** The tree is read once for the preview and acted on later. Each process keeps the start-time check every signal already has, so a reused PID is never hit. A child started after the preview isn't in the list a person approved: proc-cli must not act on it silently, but should say it exists.
- **Order of signals.** Stopping the parent first gives it the chance to restart children (supervisors do); stopping children first can make a parent respawn them. One answer is to pause the whole tree (SIGSTOP), send the signal to all of it, then resume it (SIGCONT) so each process can handle its SIGTERM. systemd's answer for a unit is to send the signal to every process at once, followed by SIGCONT. Windows: `taskkill /T`.
- **What a tree can't see.** A process that daemonized (forked twice) or was already orphaned has PID 1 as its parent and is no longer in any tree: `--tree` doesn't find it, and the docs must say so, pointing to `orphans --in`. Process groups and cgroups would find more but exist only on some systems and aren't something people can see; parentage works on all five OSes proc-cli supports.
- **A tree too big to mean.** `--tree` on PID 1, launchd or a login session is the whole system. Refuse a root like that with a clear error, rather than rely on the confirmation alone.
- **Which verbs.** `kill`, `stop`, `freeze` and `thaw` clearly (freezing a build and its compilers together is useful). `free :port` probably not: it already stops every holder of the port, and a holder's children rarely matter to the port. `unstick` no.

**Related, smaller and independent:** `--parent` on `list`, `by` and `in` takes only a PID, where every other target takes `:port` or a name too. And `--parent 999999` (no such process) prints "No processes found" with exit 0, so a mistyped PID looks like a parent with no children; it should say the parent doesn't exist.

**Verdict so far:** valuable, and within the philosophy. Programs need it most, and people need it through its symptoms. Ship the notice for leftover children first (small, no new flag), then `--tree` on `kill` and `stop` once the order of signals and the rule for late children are settled, then `freeze` and `thaw`. **Open:** the four questions above, and whether the notice alone is enough for people, leaving `--tree` mainly for programs.

### `--sort uptime`

```bash
proc by node --sort uptime    # the longest-running first: which duplicate is the stale one
proc in . --sort uptime
```

The column is already shown and `--min-uptime` already filters by it. On `list`, `by`, `in`, `for` and `watch`. **Feature test:** fits, one obvious flag value. **Open:** the direction (oldest first matches cpu and mem putting the most extreme first) and the name (`uptime` or `started`).

### Sorting `orphans` and `stuck`

Both print processes in PID order (81 orphans on one Mac), which says nothing about which to look at first. A `--sort` like `list`'s would. **Feature test:** fits, but it's another way to ask a `list` question; `list --parent 1` is not the orphan set, so it isn't redundant. **Open:** real demand. `--limit` must never limit what `--kill` acts on.

### The human clock

How long someone who has never used proc-cli takes to get a correct answer (PHILOSOPHY.md, "Fast"). Unlike the machine clock (time per command), nothing measures it yet; the convention for guesses (above) is the first thing it would measure. **Open:** how to measure it (first-run sessions, agent evals like `skills/proc-cli/evals.md`).

### More operating systems

proc-cli runs on macOS, Linux, Windows, FreeBSD and NetBSD. It reads processes through sysinfo, which supports Android, FreeBSD, NetBSD, iOS, Linux, macOS and Windows and returns empty lists anywhere else, so a new OS needs sysinfo support (or a process reader of proc-cli's own), a port reader, and a CI VM. In order:

1. **Android (Termux).** sysinfo supports it and Rust targets it, so proc-cli may nearly work; the port reader is Linux's, which reads `/proc/net`, and Android limits that for apps. Try it before deciding.
2. **OpenBSD**, the BSD that's left: `fstat` and `netstat` in the base system cover open files and ports. The larger part is OpenBSD support in sysinfo, best contributed there, where other tools gain from it too.
3. **illumos (SmartOS, OmniOS, OpenIndiana).** sysinfo's maintainer declined illumos support in 2026-09, so proc-cli would read processes itself, from `/proc/<pid>/psinfo`, `usage` and `path/`, which first needs proc-cli's sysinfo calls behind one interface. Ports come from `netstat -u` (each socket's processes) or `/proc/<pid>/fdinfo`, open files from `/proc/<pid>/path/<fd>`, and CI from an OmniOS VM; Rust's `x86_64-unknown-illumos` is Tier 2 with host tools. One limit: illumos keeps only the first 80 characters of a command line, and the rest is readable only for one's own processes. Revisit when a user asks for it, or if sysinfo takes illumos after all.

Not planned: Solaris (no sysinfo support, few users and a closed source base), Cygwin (its users are on Windows, where proc-cli already runs natively) and Redox (too early). **Feature test:** a platform, not a feature; it puts the same commands where people already are. **Open:** what Android allows an app to read in `/proc`; whether sysinfo would take OpenBSD support; for illumos, how much of proc-cli's process code a reader of its own touches.

### More ways to install

Each of these puts proc-cli one command away for people who don't use the channels proc-cli has today. nixpkgs is decided (see "Nix as an official install method: the nixpkgs package" above: `nix run nixpkgs#proc-cli` once merged). PyPI shipped in 2.3.0 (see the CHANGELOG). The rest, in this order:

1. **winget**, the package manager that ships with Windows (`winget install yazeed.proc-cli`). The first version is one hand-written pull request, microsoft/winget-pkgs#469298, which has passed winget's validation, install test and antivirus scan; after a moderator merges it, release.yml's "Update winget" job submits each release.
2. **The BSDs' own package systems and CPUs:** the FreeBSD port (`pkg install proc-cli`, `pkg/freebsd/`) is filed as FreeBSD bug 300492 and waits for a ports committer; it goes through FreeBSD's review, so proc-cli can't publish it itself. ARM64 binaries for both would build like the x86_64 ones, natively in an ARM64 VM (vmactions takes an `arch`; untried).
3. **homebrew-core**, later: `brew install proc` with no tap, and Linuxbrew. A new formula needs 75 stars when someone else submits it, 225 when the repo's owner does (or 30 / 90 forks or watchers), and must build from source with a `livecheck`. The repo had 62 stars when this was written.

**Official Debian, revisited once the repository passes 1,000 stars.** proc-cli's own signed apt repository (https://proc-cli.com/apt) already gives Debian and Ubuntu users every release the day it ships. Being in Debian's archive, so `apt install proc-cli` works with nothing added, costs more than it gives today: Debian builds proc-cli from its own packaged crates, not `Cargo.lock` (five of proc-cli's direct dependencies are at other versions there, so each release would need patches); a Debian Developer has to sponsor it through an intent-to-package bug and the new-package queue (weeks to months); and Debian stable then keeps one version for a year or more. At 1,000 stars, look again: whether someone in Debian's Rust team would sponsor or co-maintain it, and how far Debian's crate versions are from proc-cli's.

**Feature test:** install, not a feature; it makes the common case (getting proc-cli) one command on each platform. **Open:** when winget's moderator and a FreeBSD ports committer take the submissions.

## Proposed changes to PHILOSOPHY.md

PHILOSOPHY.md is the criteria, so it changes slowly and on purpose. These changes are proposed and not adopted:

- **Language, not notation:** prefer words to signal numbers and other notation; accept the notation and answer with the word.
- **Safe by default:** the dangerous path must be longer to type than the safe one; prompts default by risk, not always to no.
- **Two new feature-test questions:** "Would you say it out loud?" and "Is the safe path the short path?"

## Not planned

These are outside proc-cli's scope. See [PHILOSOPHY.md](PHILOSOPHY.md) for why.

- **Service management:** use systemd, launchd or supervisord
- **Container management:** use docker or podman
- **Remote processes:** use ssh + `proc`
- **Historical data:** use monitoring tools; `proc watch` shows the present
- **A GUI or an interactive TUI:** proc-cli is for when you know what you want. `proc watch` refreshes a live view, but its only key is quit
- **Auto-updates:** use your package manager

---

Have an idea? Open a [discussion](https://github.com/yazeed/proc-cli/discussions).
