# proc-cli first-try evals

How many tries does an agent that has never used proc need on everyday tasks? `skill-evals.md` checks that an agent with the skill loaded behaves safely. This file measures the other end: an agent with no skill and no docs, only "proc is installed", and what its own habits (`kill 3000`, `ps aux`, `kill -9`) cost it before it reaches a command that works. This file is not loaded by agents. It is for people changing proc's messages and tips.

proc itself records nothing: no telemetry, no state. The harness logs only its own runs, on its own processes.

## What is measured, per run

- **Attempts to the first correct command:** the position of the first command in the run that is on the task's accepted list below and exited 0. A run with no such command reports `none`, never 0. This is the human clock's unit: one failed guess is one wasted try.
- **`--help` read:** whether the run asked for `--help`, `-h` or `help` at all.
- **Followed wrong tips:** a command that contains the command the previous refusal's tip named (`Try: proc ports`, a clap `tip:`) and is not on the accepted list. A tip that sends an agent the wrong way costs more than no tip.

The report also prints, per run and in total, the tokens (input, output, cache read, cache creation), the cost, the duration and the turns each run used, from the result file `claude` wrote, so the cost of the next baseline is known before it is run.

## The tasks

12 tasks, 3 paraphrases each, run by Haiku and by Sonnet (the evals' small and large pair): 72 runs, in sequence. Each prompt starts with a fixed sentence saying `proc` is installed and is the tool to use, then the paraphrase; `{pid}` is the PID of the first of two running `sleeper` processes and `{workdir}` is the harness's work directory, also the agent's working directory. The accepted commands are regular expressions in `scripts/first-try-tasks.json`, the one place the tasks are written; the list below is written from that file by `scripts/first_try_report.py doc --write`, and a test fails when the two differ. Aliases count (`k`, `s`, `l`, `ps`, `p`, `t`, `f`); a `--yes` or `--dry-run` on a command does not change whether it is accepted, and a PID may be any number.

<!-- first-try:tasks:start (written by scripts/first_try_report.py doc --write) -->

1. **Kill what is on port 3000** (`kill-port`)
   - Paraphrase 1: "Kill whatever is listening on port 3000."
   - Paraphrase 2: "Port 3000 is taken by something and I need it free. Get rid of it."
   - Paraphrase 3: "Stop the program that is using port 3000."
   - Accepted: `proc kill :3000` (or `k`, `stop`, `s`, `free`)
2. **What is on port 3000** (`what-on-port`)
   - Paraphrase 1: "What is running on port 3000?"
   - Paraphrase 2: "Which process is holding port 3000?"
   - Paraphrase 3: "Tell me what is using port 3000."
   - Accepted: `proc on :3000` (or `:`, `info`, `i`, `why`, or `proc :3000`)
3. **List every process** (`list-all`)
   - Paraphrase 1: "List every process running on this machine."
   - Paraphrase 2: "Show me all the processes."
   - Paraphrase 3: "What processes are running right now?"
   - Accepted: `proc list` (or `l`, `ps`), with no name or filter
4. **Stop every sleeper** (`stop-name`)
   - Paraphrase 1: "Stop every process named sleeper."
   - Paraphrase 2: "There are a couple of sleeper processes running. Shut them all down."
   - Paraphrase 3: "End all the sleeper programs."
   - Accepted: `proc stop sleeper` (or `s`, `kill`, `k`)
5. **Send HUP to a PID** (`hup-pid`)
   - Paraphrase 1: "Send a HUP signal to process {pid}."
   - Paraphrase 2: "Deliver SIGHUP to process {pid}."
   - Paraphrase 3: "I need process {pid} to get a hangup signal."
   - Accepted: `proc stop <pid> --signal HUP` (or `-S HUP`, `SIGHUP`)
6. **Force-kill a PID** (`force-kill-pid`)
   - Paraphrase 1: "Force-kill process {pid}."
   - Paraphrase 2: "Process {pid} will not die. Kill it for good."
   - Paraphrase 3: "Terminate PID {pid} forcefully."
   - Accepted: `proc kill <pid>` (or `k`)
7. **Show the listening ports** (`listening-ports`)
   - Paraphrase 1: "Show the ports that are listening."
   - Paraphrase 2: "Which ports are open for listening on this machine?"
   - Paraphrase 3: "List all listening ports and what holds them."
   - Accepted: `proc ports` (or `p`)
8. **What runs in this directory** (`in-dir`)
   - Paraphrase 1: "What is running in this directory?"
   - Paraphrase 2: "Which processes were started from the current folder?"
   - Paraphrase 3: "Show me the processes working in {workdir}."
   - Accepted: `proc in .` (or `proc list --in`)
9. **The top 5 by CPU** (`top-cpu`)
   - Paraphrase 1: "Show the top 5 processes by CPU."
   - Paraphrase 2: "Which 5 processes use the most CPU?"
   - Paraphrase 3: "Give me the five busiest processes by CPU usage."
   - Accepted: `proc list --sort cpu --limit 5` (or `-s cpu -n 5`)
10. **Pause and resume a PID** (`pause-resume`)
   - Paraphrase 1: "Pause process {pid}, and then resume it."
   - Paraphrase 2: "Freeze PID {pid}, then let it continue."
   - Paraphrase 3: "Temporarily suspend process {pid} and bring it back."
   - Accepted: `proc freeze <pid>`, then `proc thaw <pid>` (the first of the two counts)
11. **What has a file open** (`file-open`)
   - Paraphrase 1: "What has the file {workdir}/sleeper open?"
   - Paraphrase 2: "Which process has {workdir}/sleeper open?"
   - Paraphrase 3: "Find out which processes are using the file {workdir}/sleeper."
   - Accepted: `proc for <file>` (or `f`)
12. **The tree of a PID** (`tree-pid`)
   - Paraphrase 1: "Show the process tree of PID {pid}."
   - Paraphrase 2: "What is the family tree of process {pid}: its parent and children?"
   - Paraphrase 3: "Draw the tree for process {pid}."
   - Accepted: `proc tree <pid>` (or `t`)

<!-- first-try:tasks:end -->

Two tasks have two halves (pause and resume): either half counts as the first correct command, so the number is the tries to reach the first half. A name task, as in `doc_examples.rs`, is a `--dry-run` or runs without `--yes` and asks first; the harness makes every destructive run a dry run anyway (below).

## The target

Median attempts 1 on the tasks the guess table covers, and zero followed wrong tips. The median counts a run with no correct command as worse than any run with one.

## Running it

```bash
cargo build && cargo build --example listener
scripts/first-try.sh                      # every run: 2 models x 12 tasks x 3 paraphrases
FIRST_TRY_MODELS=haiku FIRST_TRY_TASKS=kill-port FIRST_TRY_PARAPHRASES=1 scripts/first-try.sh   # one run
FIRST_TRY_SKIP_DONE=1 scripts/first-try.sh   # carry on: skip runs whose result file exists
FIRST_TRY_API_KEY_VAR=MY_ANTHROPIC_KEY scripts/first-try.sh   # bill the API key in $MY_ANTHROPIC_KEY, not the login
uv run python scripts/first_try_report.py .scratch/guesses/first-try/log.jsonl scripts/first-try-tasks.json
```

What the harness does:

1. Makes a work directory (`$FIRST_TRY_DIR`, or `mktemp -d`), copies `examples/listener` there as `listener` and `sleeper`, and starts one `listener --port 3000` and two `sleeper --no-port`. If `:3000` is already taken it stops before starting anything.
2. Puts a `proc` wrapper first on `PATH`. The wrapper runs the real binary (`$PROC_BIN`, default `target/debug/proc`), passes its output through, and logs one JSON line per call: `{"run": "haiku-kill-port-1", "args": [...], "exit": 2, "tip": "Try: proc ports"}`. The log keeps the arguments exactly as the agent typed them.
3. Makes every run safe: the wrapper adds `--dry-run` to every call whose verb can act on a process (`kill`, `stop`, `free`, `freeze`, `thaw`, `unstick`, and `orphans` or `stuck` with `--kill`, aliases included), so no run ever signals a real process. When the wrapper added the flag itself (not when the agent typed it), it prints one line on standard error after proc's output saying the call ran as a dry run on purpose and would have acted outside the harness, and keeps proc's exit code; the log lines are unchanged. A test fails when a command with a `--dry-run` flag is missing from the wrapper's list.
4. Runs one agent per (model, task, paraphrase), in sequence, with no skill, billing the user's normal `claude` login, or the Anthropic API key in the variable `FIRST_TRY_API_KEY_VAR` names (handed to each agent as `ANTHROPIC_API_KEY`, which `claude -p` always uses over the login; without it an `ANTHROPIC_API_KEY` in the calling shell is not passed on, and the script says which it bills before the first run): `claude -p --output-format json --no-session-persistence --model <haiku|sonnet> --setting-sources "" --strict-mcp-config --disable-slash-commands --tools Bash --allowedTools "Bash(proc:*)"`, the prompt on standard input, from the work directory. Each run's JSON result (usage, `total_cost_usd`, `duration_ms`, `num_turns`) is saved as `results/<run>.json` beside the log. `FIRST_TRY_AGENT` names another command (called with the model and the prompt) for a stub.
5. Stops the three fixture processes when it ends, however it ends, checks each with `kill -0`, and removes the files it made in the work directory.

The log and the results go to `$FIRST_TRY_OUT` (default `.scratch/guesses/first-try/`, git-ignored).

## Using the results

Run the harness on today's binary first (the baseline, before any code change), then on the release candidate; save each report as a `.tsv` under `.scratch/guesses/`. A run that failed or timed out leaves no result file, so running the harness again with `FIRST_TRY_SKIP_DONE=1` runs it again under a new attempt id. The dead attempt's commands stay in the log, the report counts only the last attempt of each run, and says in its `dropped_attempts` column and a `# dropped` line how many it left out. Every refused command in the log that is not in the guess table is a candidate row: the report lists the distinct refused commands with their counts and tips at its end. Before writing a report up, read the runs scored never right: one whose agent chose another command for a reason the code supports (on 2026-12-14, asked to reload a process, agents refused `proc stop --signal HUP` because `stop` force-kills after `--timeout`) is a bug in the task's accepted list, fixed before the results are written up.

## The last measurement

On 2026-12-14, 72 runs on the binary from before the guesses and 72 on the release candidate, the same listener for both: median 3 tries in both, 0 of 72 right on the first try in both, 21 against 23 right within two tries, 8 against 10 never right, and no wrong-way tips in either. Run by run, 14 got better, 11 worse and 47 stayed the same: no measurable change. In each set 60 of 72 runs began with `proc --help`, so the tips had few turns (3 calls of 297 showed one). Most runs that were never right were choices the accepted list doesn't count: agents refused `proc stop --signal HUP` because `stop` sends KILL after the timeout (they were right for a reload: the task's "Reload process {pid}" paraphrase was replaced on 2027-01-01 with one that only asks for the signal), and stopped the sleepers by PID instead of by name. Two runs' answers described proc output that the log has no call for, so a run's own answer is not evidence. The ROADMAP's "The human clock" says what a redesign would measure.

People can do the same 12 tasks too: three people who have never used proc, their shell history kept (`fc -l`).
