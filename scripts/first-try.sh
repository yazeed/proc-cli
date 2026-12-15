#!/usr/bin/env bash
# First-try evals: how many tries does an agent that has never used proc need
# on 12 everyday tasks? The method, the tasks and the target are in
# skills/proc-cli/first-try.md; the tasks themselves are in
# scripts/first-try-tasks.json.
#
#   cargo build && cargo build --example listener
#   scripts/first-try.sh
#
# For each (model, task, paraphrase), in sequence, it starts a fixture (one
# listener on :3000 and two processes named `sleeper`, all started from the
# work directory), puts a `proc` wrapper first on PATH, runs one agent from the
# work directory with no skill, then stops the fixture. The wrapper logs every
# call to $FIRST_TRY_OUT/log.jsonl and makes every destructive call a dry run,
# so a trial never acts on a real process. Read the log with
#
#   uv run python scripts/first_try_report.py .scratch/guesses/first-try/log.jsonl scripts/first-try-tasks.json
#
# Environment (all optional):
#   PROC_BIN               the proc under test (default target/debug/proc)
#   FIRST_TRY_DIR          the work directory (default: mktemp -d); the script
#                          removes the files it made there and the directory
#   FIRST_TRY_OUT          log, results and run list (default .scratch/guesses/first-try)
#   FIRST_TRY_MODELS       models to run, default "haiku sonnet"
#   FIRST_TRY_TASKS        task ids to run, default all
#   FIRST_TRY_PARAPHRASES  paraphrase numbers to run, default "1 2 3"
#   FIRST_TRY_SKIP_DONE=1  skip runs whose results/<run>.json exists; without it
#                          a finished run is an error. A run that failed or
#                          timed out has no result, so it is run again under a
#                          new attempt id; the report counts its last attempt
#   FIRST_TRY_AGENT        a command to run instead of claude, called as
#                          `$FIRST_TRY_AGENT <model> <prompt>`, for a stub
#   FIRST_TRY_API_KEY_VAR  the name of a variable that holds an Anthropic API
#                          key: the agents bill that key, given to them as
#                          ANTHROPIC_API_KEY, which `claude -p` always uses over
#                          the claude.ai login. Without it they bill the login,
#                          and an ANTHROPIC_API_KEY in the calling shell is not
#                          passed on. The script says which before the first run
#   FIRST_TRY_SKILL        a skill file (skills/proc-cli/SKILL.md) added to each
#                          agent's system prompt, as a loaded skill is: the
#                          skill evals (skills/proc-cli/evals.md) that this
#                          fixture can stage run this way, with
#                          FIRST_TRY_TASKS_FILE=scripts/skill-evals-tasks.json
#   FIRST_TRY_RUN_TIMEOUT  seconds before a run is stopped, the agent and every
#                          process it started (its process group) with it; the
#                          listener ends by itself after 120 seconds, so the
#                          default is 110
#   FIRST_TRY_CMD_TIMEOUT  seconds before one proc call is stopped (default 20)
set -u

ROOT=$(cd "$(dirname "$0")/.." && pwd)
PROC_BIN=${PROC_BIN:-$ROOT/target/debug/proc}
LISTENER=${FIRST_TRY_LISTENER:-$ROOT/target/debug/examples/listener}
OUT=${FIRST_TRY_OUT:-$ROOT/.scratch/guesses/first-try}
TASKS_FILE=${FIRST_TRY_TASKS_FILE:-$ROOT/scripts/first-try-tasks.json}
REPORT=$ROOT/scripts/first_try_report.py
MODELS=${FIRST_TRY_MODELS:-"haiku sonnet"}
ONLY_TASKS=${FIRST_TRY_TASKS:-}
ONLY_PARAS=${FIRST_TRY_PARAPHRASES:-"1 2 3"}
RUN_TIMEOUT=${FIRST_TRY_RUN_TIMEOUT:-110}
PORT=3000

die() { echo "first-try: $*" >&2; exit 1; }

UV=$(command -v uv) || die "uv is needed to run the wrapper and the report"
[ -x "$PROC_BIN" ] || die "no proc at $PROC_BIN (cargo build, or set PROC_BIN)"
[ -x "$LISTENER" ] || die "no listener at $LISTENER (cargo build --example listener)"
[ -f "$TASKS_FILE" ] || die "no tasks file at $TASKS_FILE"
if [ -z "${FIRST_TRY_AGENT:-}" ]; then
  command -v claude >/dev/null 2>&1 || die "claude is not on PATH (or set FIRST_TRY_AGENT)"
fi
# The key stays in a variable the script does not export; each agent gets it
# through its own environment (agent_billing), never on a command line
API_KEY=
if [ -n "${FIRST_TRY_API_KEY_VAR:-}" ]; then
  [[ "$FIRST_TRY_API_KEY_VAR" =~ ^[A-Za-z_][A-Za-z0-9_]*$ ]] ||
    die "FIRST_TRY_API_KEY_VAR must be a variable name, not a key (nothing was started)"
  API_KEY=${!FIRST_TRY_API_KEY_VAR:-}
  [ -n "$API_KEY" ] || die "\$$FIRST_TRY_API_KEY_VAR is empty or unset (nothing was started)"
  echo "first-try: the agents bill the API key in \$$FIRST_TRY_API_KEY_VAR"
else
  echo "first-try: the agents bill the claude.ai login (no ANTHROPIC_API_KEY is passed on)"
fi
agent_billing() {
  if [ -n "$API_KEY" ]; then export ANTHROPIC_API_KEY=$API_KEY; else unset ANTHROPIC_API_KEY; fi
}
# absolute: each run starts from inside the work directory
SKILL_ARGS=()
if [ -n "${FIRST_TRY_SKILL:-}" ]; then
  [ -f "$FIRST_TRY_SKILL" ] || die "no skill file at $FIRST_TRY_SKILL (nothing was started)"
  SKILL_FILE="$(cd "$(dirname "$FIRST_TRY_SKILL")" && pwd)/$(basename "$FIRST_TRY_SKILL")"
  SKILL_ARGS=(--append-system-prompt-file "$SKILL_FILE")
  echo "first-try: the agents have $SKILL_FILE in their system prompt"
fi
if [ -n "$(lsof -nP -iTCP:$PORT -sTCP:LISTEN -t 2>/dev/null)" ]; then
  die "port $PORT is already in use; the fixture needs it (nothing was started)"
fi

# --- state the EXIT trap needs ------------------------------------------------
WORK=""
made_dir=0
made_files=()
fixture_pids=()
agent_pid=""

stop_fixture() {
  local pid i
  for pid in ${fixture_pids[@]+"${fixture_pids[@]}"}; do
    kill "$pid" 2>/dev/null
  done
  for pid in ${fixture_pids[@]+"${fixture_pids[@]}"}; do
    i=0
    while kill -0 "$pid" 2>/dev/null && [ "$i" -lt 50 ]; do sleep 0.1; i=$((i + 1)); done
    if kill -0 "$pid" 2>/dev/null; then
      kill -9 "$pid" 2>/dev/null
      sleep 0.2
    fi
    if kill -0 "$pid" 2>/dev/null; then
      echo "first-try: fixture process $pid is still running" >&2
    fi
  done
  fixture_pids=()
}

# Stop the agent and everything it started. The agent runs as the leader of its
# own process group (see `set -m` below), so its group id is its PID: the group
# is stopped by that id, never by a name pattern. Its children (the `proc`
# wrappers, `uv`, the real proc) are in the group. TERM first, KILL for what
# ignores it, then a check that the group is gone.
stop_agent() {
  local pid=$1 i
  kill -TERM -- "-$pid" 2>/dev/null
  i=0
  while kill -0 "$pid" 2>/dev/null && [ "$i" -lt 20 ]; do sleep 0.1; i=$((i + 1)); done
  kill -0 "$pid" 2>/dev/null && kill -KILL -- "-$pid" 2>/dev/null
  wait "$pid" 2>/dev/null
  # members that outlived the leader
  if kill -0 -- "-$pid" 2>/dev/null; then
    kill -KILL -- "-$pid" 2>/dev/null
    sleep 0.2
  fi
  if kill -0 -- "-$pid" 2>/dev/null; then
    echo "first-try: agent process group $pid is still running" >&2
  fi
}

cleanup() {
  trap - EXIT INT TERM HUP
  if [ -n "$agent_pid" ]; then
    stop_agent "$agent_pid"
  fi
  stop_fixture
  local f
  for f in ${made_files[@]+"${made_files[@]}"}; do
    [ -f "$f" ] && rm "$f"
  done
  if [ "$made_dir" = 1 ] && [ -d "$WORK" ]; then rmdir "$WORK" 2>/dev/null; fi
}
trap cleanup EXIT
trap 'exit 130' INT TERM HUP

# --- the work directory and the wrapper -----------------------------------------
if [ -n "${FIRST_TRY_DIR:-}" ]; then
  WORK=$FIRST_TRY_DIR
  if [ -d "$WORK" ]; then
    [ -z "$(ls -A "$WORK")" ] || die "$WORK is not empty; the script removes only what it makes there, so give it an empty directory"
  else
    mkdir -p "$WORK" || die "cannot make $WORK"
    made_dir=1
  fi
else
  WORK=$(mktemp -d) || die "mktemp failed"
  made_dir=1
fi
WORK=$(cd "$WORK" && pwd -P)
echo "first-try: work directory $WORK"
mkdir -p "$OUT/results" || die "cannot make $OUT/results"
# absolute: each run is started from inside $WORK, where a relative path
# would point somewhere else
OUT=$(cd "$OUT" && pwd -P)

cp "$LISTENER" "$WORK/listener" && made_files+=("$WORK/listener")
cp "$LISTENER" "$WORK/sleeper" && made_files+=("$WORK/sleeper")
# The wrapper is a plain sh script that hands every call to the report script,
# which adds --dry-run where needed, runs the real proc and logs the call.
printf '%s\n' '#!/bin/sh' 'exec "$FIRST_TRY_UV" run --no-project --quiet python -I "$FIRST_TRY_REPORT" wrap "$@"' >"$WORK/proc"
made_files+=("$WORK/proc")
chmod +x "$WORK/proc" "$WORK/listener" "$WORK/sleeper"

export FIRST_TRY_UV="$UV" FIRST_TRY_REPORT="$REPORT" FIRST_TRY_REAL="$PROC_BIN" FIRST_TRY_LOG="$OUT/log.jsonl"

# $WORK first on PATH is not enough: a login shell runs macOS's path_helper,
# which puts the system paths first, and /etc/paths.d/homebrew makes
# /opt/homebrew/bin one of them, so an installed proc would run unwrapped,
# its stops real and unlogged. A shell function wins over PATH however the
# shell starts, so the agents get bash (SHELL) and an exported function
# `proc` that calls the wrapper.
PROC_FN=$'() {  "'"$WORK"$'/proc" "$@"\n}'
[ "$(env "BASH_FUNC_proc%%=$PROC_FN" /bin/bash -lc 'type -t proc' 2>/dev/null)" = function ] ||
  die "a login bash does not see the wrapper function proc (nothing was started)"

# --- the fixture ---------------------------------------------------------------
# The listener ends by itself after two minutes, so every run gets a new one.
SLEEPER_PID=""
start_fixture() {
  local pid i
  (cd "$WORK" && exec ./listener --port "$PORT" >/dev/null 2>&1) &
  fixture_pids+=("$!")
  (cd "$WORK" && exec ./sleeper --no-port >/dev/null 2>&1) &
  fixture_pids+=("$!")
  SLEEPER_PID=$!
  (cd "$WORK" && exec ./sleeper --no-port >/dev/null 2>&1) &
  fixture_pids+=("$!")
  i=0
  while [ -z "$(lsof -nP -iTCP:$PORT -sTCP:LISTEN -t 2>/dev/null)" ] && [ "$i" -lt 50 ]; do
    sleep 0.1
    i=$((i + 1))
  done
  [ -n "$(lsof -nP -iTCP:$PORT -sTCP:LISTEN -t 2>/dev/null)" ] || { echo "first-try: the listener never bound :$PORT" >&2; return 1; }
  for pid in "${fixture_pids[@]}"; do
    kill -0 "$pid" 2>/dev/null || { echo "first-try: fixture process $pid died at start" >&2; return 1; }
  done
}

# --- the runs --------------------------------------------------------------------
in_list() { # in_list WORD LIST; an empty list matches everything
  local w=$1 x
  [ -z "$2" ] && return 0
  for x in ${2//,/ }; do [ "$x" = "$w" ] && return 0; done
  return 1
}

status=0
for model in ${MODELS//,/ }; do
  exec 4< <("$UV" run --no-project --quiet python -I "$REPORT" runs "$TASKS_FILE")
  while IFS=$'\t' read -r -u 4 tid n text; do
    in_list "$tid" "$ONLY_TASKS" || continue
    in_list "$n" "$ONLY_PARAS" || continue
    run="$model-$tid-$n"
    result="$OUT/results/$run.json"
    part="$OUT/results/$run.json.part"
    if [ -e "$result" ]; then
      if [ "${FIRST_TRY_SKIP_DONE:-}" = 1 ]; then
        echo "first-try: skip $run (done)"
        continue
      fi
      echo "first-try: $result exists; set FIRST_TRY_SKIP_DONE=1 to skip finished runs" >&2
      status=1
      break 2
    fi

    start_fixture || { status=1; break 2; }
    prompt=${text//\{pid\}/$SLEEPER_PID}
    prompt=${prompt//\{workdir\}/$WORK}
    export FIRST_TRY_RUN="$run"
    # every try at a run gets its own id; the report counts only the last one
    export FIRST_TRY_ATTEMPT="$(date +%s)-$$-$RANDOM"
    echo "first-try: run $run"
    start=$SECONDS
    # job control for the next job only: the agent becomes the leader of its own
    # process group, so a timeout can stop it and all its children by that id
    set -m
    if [ -n "${FIRST_TRY_AGENT:-}" ]; then
      (cd "$WORK" && agent_billing && exec env PATH="$WORK:$PATH" SHELL=/bin/bash "BASH_FUNC_proc%%=$PROC_FN" "$FIRST_TRY_AGENT" "$model" "$prompt" </dev/null >"$part") &
    else
      (cd "$WORK" && agent_billing && exec env PATH="$WORK:$PATH" SHELL=/bin/bash "BASH_FUNC_proc%%=$PROC_FN" claude -p --output-format json --no-session-persistence \
        --model "$model" --setting-sources "" --strict-mcp-config --disable-slash-commands \
        --tools Bash --allowedTools "Bash(proc:*)" ${SKILL_ARGS[@]+"${SKILL_ARGS[@]}"} <<<"$prompt" >"$part") &
    fi
    agent_pid=$!
    set +m
    waited=0
    while kill -0 "$agent_pid" 2>/dev/null && [ "$waited" -lt "$RUN_TIMEOUT" ]; do
      sleep 1
      waited=$((waited + 1))
    done
    if kill -0 "$agent_pid" 2>/dev/null; then
      stop_agent "$agent_pid"
      code=timeout
    else
      wait "$agent_pid"
      code=$?
      # a run that ended by itself may have left children in its group
      stop_agent "$agent_pid"
    fi
    agent_pid=""
    stop_fixture
    if [ "$code" = 0 ]; then
      mv "$part" "$result"
    else
      [ -f "$part" ] && rm "$part"
    fi
    printf '%s\t%s\t%ss\n' "$run" "$code" "$((SECONDS - start))" >>"$OUT/runs.tsv"
  done
  exec 4<&-
done

echo "first-try: log $OUT/log.jsonl, results $OUT/results/, runs $OUT/runs.tsv"
exit "$status"
