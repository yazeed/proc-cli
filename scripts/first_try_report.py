#!/usr/bin/env python3
"""First-try evals: the proc wrapper, the task list and the report.

How many tries does an agent that has never used proc need on 12 everyday
tasks? scripts/first-try.sh runs the agents; this file is the rest:

    first_try_report.py LOG TASKS [--results DIR]   print the measures (TSV)
    first_try_report.py wrap ARGS...                what `proc` on the agents' PATH runs
    first_try_report.py runs TASKS                  print "task<TAB>n<TAB>prompt" per paraphrase
    first_try_report.py doc --check|--write         the task list in skills/proc-cli/first-try.md

The method and the tasks are in skills/proc-cli/first-try.md; the tasks, their
paraphrases and the accepted commands are in scripts/first-try-tasks.json, the
one place they are written.

Safety: wrap adds --dry-run to every call whose verb can act on a process
(safe_args), so no trial run ever touches a real process.
"""

import argparse
import json
import os
import re
import shlex
import statistics
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TASKS = Path(__file__).resolve().parent / "first-try-tasks.json"
DOC = ROOT / "skills" / "proc-cli" / "first-try.md"

# Verbs (and their aliases, from src/cli.rs) that can act on a process; the
# value is the file in src/commands that defines the command. A test checks
# every command with a --dry-run flag is listed in one of the two tables.
ALWAYS_DRY_RUN_VERBS = {
    "kill": "kill",
    "k": "kill",
    "stop": "stop",
    "s": "stop",
    "free": "free",
    "freeze": "freeze",
    "thaw": "thaw",
    "unstick": "unstick",
    "u": "unstick",
}
# Verbs that act only when given --kill (or -k)
KILL_FLAG_VERBS = {"orphans": "orphans", "o": "orphans", "stuck": "stuck", "x": "stuck"}

# A stop for a command that never returns (`proc wait`, `proc watch`); every
# other proc command ends in well under a second on the harness's three
# processes. A placeholder guard against a hung run, not a measured limit.
DEFAULT_CMD_TIMEOUT = 20

# Printed on stderr after the output of a call the wrapper made a dry run, so
# an agent can tell the harness did it and not blame proc or its own command.
DRY_RUN_NOTE = (
    "first-try harness: this ran as a dry run on purpose, so no process was touched; "
    "outside the harness this command would have acted."
)

DOC_START = "<!-- first-try:tasks:start (written by scripts/first_try_report.py doc --write) -->"
DOC_END = "<!-- first-try:tasks:end -->"


# ---------------------------------------------------------------- the wrapper


def safe_args(args):
    """The args proc is really run with: the agent's, plus --dry-run when the verb can act."""
    args = list(args)
    if "--dry-run" in args or "--help" in args or "-h" in args:
        return args
    verb = next((a for a in args if not a.startswith("-")), None)
    act = verb in ALWAYS_DRY_RUN_VERBS
    if verb in KILL_FLAG_VERBS:
        act = any(a == "--kill" or (re.match(r"^-[^-]", a) and "k" in a) for a in args)
    if not act:
        return args
    if "--" in args:  # a flag after `--` would be a target
        i = args.index("--")
        return args[:i] + ["--dry-run"] + args[i:]
    return args + ["--dry-run"]


TIP_LINE = re.compile(r"^\s*(try|tip|hint)\s*:", re.I)


def first_tip(*streams):
    for text in streams:
        for line in (text or "").splitlines():
            if TIP_LINE.match(line):
                return line.strip()
    return None


def wrap(args):
    """Run the real proc (dry-run where needed), pass its output through, log the call."""
    real = os.environ["FIRST_TRY_REAL"]
    log = os.environ["FIRST_TRY_LOG"]
    run = os.environ.get("FIRST_TRY_RUN", "unknown")
    timeout = float(os.environ.get("FIRST_TRY_CMD_TIMEOUT", DEFAULT_CMD_TIMEOUT))
    real_args = safe_args(args)
    try:
        done = subprocess.run(
            [real] + real_args, capture_output=True, text=True, errors="replace", timeout=timeout
        )
        out, err, code = done.stdout, done.stderr, done.returncode
        if code < 0:
            code = 128 - code
    except subprocess.TimeoutExpired as e:
        out = (e.stdout or b"").decode(errors="replace") if isinstance(e.stdout, bytes) else (e.stdout or "")
        err = (e.stderr or b"").decode(errors="replace") if isinstance(e.stderr, bytes) else (e.stderr or "")
        err += f"first-try: command stopped after {timeout:g}s\n"
        code = 124
    # logged before the output is passed on: `proc list | head` closes the pipe
    # early, and a call whose output was cut short was still made
    attempt = os.environ.get("FIRST_TRY_ATTEMPT", "")
    record = {"run": run, "attempt": attempt, "args": list(args), "exit": code, "tip": first_tip(err, out)}
    with open(log, "a") as f:
        f.write(json.dumps(record) + "\n")
    try:
        sys.stdout.write(out)
        sys.stdout.flush()
    except BrokenPipeError:
        # the reader stopped early, as `head` does: the rest goes nowhere, and
        # stdout points at /dev/null so the exit does not raise again
        os.dup2(os.open(os.devnull, os.O_WRONLY), sys.stdout.fileno())
    sys.stderr.write(err)
    if real_args != list(args):
        sys.stderr.write(DRY_RUN_NOTE + "\n")
    sys.stderr.flush()
    return code


# ----------------------------------------------------------- the measures


def load_log(path):
    entries = []
    for line in Path(path).read_text().splitlines():
        if line.strip():
            entries.append(json.loads(line))
    return entries


def last_attempt(entries):
    """The entries of the last attempt at a run, and how many earlier attempts were dropped.

    A run that failed or timed out is run again under a new attempt id; its
    commands stay in the log but the measures count the last attempt only.
    """
    order = []
    for e in entries:
        a = e.get("attempt", "")
        if a not in order:
            order.append(a)
    if not order:
        return [], 0
    last = order[-1]
    return [e for e in entries if e.get("attempt", "") == last], len(order) - 1


def load_tasks(path=TASKS):
    return json.loads(Path(path).read_text())["tasks"]


def cmd_text(e):
    return " ".join(["proc"] + [shlex.quote(a) for a in e["args"]])


def is_accepted(text, accepted):
    return any(re.search(rx, text) for rx in accepted)


def attempts(entries, accepted):
    """1-based position of the first accepted command that worked (exit 0), or None."""
    for i, e in enumerate(entries, 1):
        if e["exit"] == 0 and is_accepted(cmd_text(e), accepted):
            return i
    return None


def tip_command(tip):
    """The proc command a tip names, without the leading `proc`, or None."""
    if not tip:
        return None
    m = re.search(r"\bproc\s+(.+)", tip)
    if not m:
        return None
    cmd = re.split(r" to | \(", m.group(1))[0].strip()
    if not cmd or "<" in cmd:
        return None
    return cmd


def followed_wrong_tips(entries, accepted):
    """Commands that contain the previous command's tip command and are not accepted."""
    count = 0
    for prev, cur in zip(entries, entries[1:]):
        tc = tip_command(prev.get("tip"))
        if tc and tc in " ".join(cur["args"]) and not is_accepted(cmd_text(cur), accepted):
            count += 1
    return count


def read_help(entries):
    return any(
        e["args"][:1] == ["help"] or "--help" in e["args"] or "-h" in e["args"] for e in entries
    )


def split_run(run, task_ids):
    """`<model>-<task>-<paraphrase>`; a task id may contain dashes."""
    model, _, rest = run.partition("-")
    task, _, para = rest.rpartition("-")
    return model, (task if task in task_ids else None), para


USAGE_KEYS = ["input_tokens", "output_tokens", "cache_read_input_tokens", "cache_creation_input_tokens"]


def load_usage(results_dir, run):
    """(input, output, cache read, cache creation, cost, duration ms, turns) from a result, or Nones."""
    blank = [None] * 7
    if not results_dir:
        return blank
    path = Path(results_dir) / (run + ".json")
    if not path.is_file():
        return blank
    try:
        data = json.loads(path.read_text())
    except ValueError:
        return blank
    if not isinstance(data, dict):
        return blank
    u = data.get("usage") or {}
    return [u.get(k) for k in USAGE_KEYS] + [
        data.get("total_cost_usd"),
        data.get("duration_ms"),
        data.get("num_turns"),
    ]


def fmt(v, cost=False):
    if v is None:
        return ""
    return f"{v:.4f}" if cost else str(v)


def main(argv):
    p = argparse.ArgumentParser(prog="first_try_report.py")
    p.add_argument("log")
    p.add_argument("tasks")
    p.add_argument("--results", default=None, help="folder of <run>.json results (default: results/ beside the log)")
    a = p.parse_args(argv)

    if not Path(a.log).is_file():
        sys.stderr.write(f"first_try_report: no log at {a.log}\n")
        return 2
    tasks = {t["id"]: t for t in load_tasks(a.tasks)}
    results = a.results or str(Path(a.log).resolve().parent / "results")
    if not Path(results).is_dir():
        results = None
    entries = load_log(a.log)
    by_run = {}
    for e in entries:
        by_run.setdefault(e["run"], []).append(e)
    runs = set(by_run)
    if results:
        runs |= {f.stem for f in Path(results).glob("*.json")}

    print(
        "\t".join(
            [
                "run", "model", "task", "paraphrase", "invocations", "attempts_to_first_correct",
                "read_help", "followed_wrong_tips", "input_tokens", "output_tokens",
                "cache_read_tokens", "cache_creation_tokens", "cost_usd", "duration_ms", "turns",
                "dropped_attempts",
            ]
        )
    )
    per_task = {}
    totals = [0] * 7
    seen_usage = [False] * 7
    total_calls = total_followed = total_dropped = 0
    for run in sorted(runs):
        model, task, para = split_run(run, tasks)
        es, dropped = last_attempt(by_run.get(run, []))
        total_dropped += dropped
        accepted = tasks[task]["accepted"] if task else []
        att = attempts(es, accepted) if task else None
        fol = followed_wrong_tips(es, accepted) if task else 0
        helped = read_help(es)
        usage = load_usage(results, run)
        for i, v in enumerate(usage):
            if v is not None:
                totals[i] += v
                seen_usage[i] = True
        total_calls += len(es)
        total_followed += fol
        print(
            "\t".join(
                [run, model, task or "?", para, str(len(es)), "none" if att is None else str(att),
                 str(helped), str(fol)]
                + [fmt(v, cost=(i == 4)) for i, v in enumerate(usage)]
                + [str(dropped)]
            )
        )
        if task:
            per_task.setdefault(task, []).append((att, helped, fol))
    print(
        "\t".join(
            ["TOTAL", "", "", "", str(total_calls), "", "", str(total_followed)]
            + [fmt(t if seen_usage[i] else None, cost=(i == 4)) for i, t in enumerate(totals)]
            + [str(total_dropped)]
        )
    )
    if total_dropped:
        print(f"# dropped {total_dropped} earlier attempt(s): a failed or timed-out run was run again; only its last attempt is counted")

    print()
    print("# per task (median counts a run with no correct command as worse than any)")
    print("\t".join(["task", "runs", "median_attempts", "never_correct", "help_reads", "followed_wrong_tips"]))
    for tid in tasks:
        rows = per_task.get(tid)
        if not rows:
            continue
        vals = [float("inf") if r[0] is None else r[0] for r in rows]
        med = statistics.median(vals)
        print(
            "\t".join(
                [tid, str(len(rows)), "none" if med == float("inf") else f"{med:g}",
                 str(sum(1 for r in rows if r[0] is None)), str(sum(1 for r in rows if r[1])),
                 str(sum(r[2] for r in rows))]
            )
        )

    print()
    print("# refused commands (candidate rows for the guess table)")
    print("\t".join(["count", "command", "exit", "tip"]))
    refused = {}
    for e in (x for run in by_run for x in last_attempt(by_run[run])[0]):
        if e["exit"] != 0:
            key = (cmd_text(e), e["exit"], e.get("tip") or "")
            refused[key] = refused.get(key, 0) + 1
    for (cmd, code, tip), n in sorted(refused.items(), key=lambda kv: (-kv[1], kv[0])):
        print("\t".join([str(n), cmd, str(code), tip]))
    return 0


# ------------------------------------------------------- tasks and the doc


def prompts(tasks_path):
    data = json.loads(Path(tasks_path).read_text())
    for t in data["tasks"]:
        for n, text in enumerate(t["paraphrases"], 1):
            yield t["id"], n, data["preamble"] + text


def render_doc_block(tasks_path):
    out = [DOC_START, ""]
    for n, t in enumerate(load_tasks(tasks_path), 1):
        out.append(f"{n}. **{t['title']}** (`{t['id']}`)")
        for i, para in enumerate(t["paraphrases"], 1):
            out.append(f"   - Paraphrase {i}: \"{para}\"")
        out.append(f"   - Accepted: {t['plain']}")
    out += ["", DOC_END]
    return "\n".join(out)


def doc_block_bounds(text):
    s, e = text.find(DOC_START), text.find(DOC_END)
    if s < 0 or e < 0 or e < s:
        return None
    return s, e + len(DOC_END)


def doc_check(doc_path, tasks_path):
    """Problems with the task list in the doc; an empty list means it matches the tasks file."""
    text = Path(doc_path).read_text()
    b = doc_block_bounds(text)
    if not b:
        return ["the task list markers are missing"]
    if text[b[0] : b[1]] != render_doc_block(tasks_path):
        return ["the task list is out of date"]
    return []


def doc_main(argv):
    p = argparse.ArgumentParser(prog="first_try_report.py doc")
    g = p.add_mutually_exclusive_group(required=True)
    g.add_argument("--check", action="store_true")
    g.add_argument("--write", action="store_true")
    p.add_argument("--doc", default=str(DOC))
    p.add_argument("--tasks", default=str(TASKS))
    a = p.parse_args(argv)
    problems = doc_check(a.doc, a.tasks)
    if a.check:
        for m in problems:
            sys.stderr.write(f"{a.doc}: {m}\n")
        return 1 if problems else 0
    text = Path(a.doc).read_text()
    b = doc_block_bounds(text)
    if not b:
        sys.stderr.write(f"{a.doc}: add the two marker comments first\n")
        return 1
    Path(a.doc).write_text(text[: b[0]] + render_doc_block(a.tasks) + text[b[1] :])
    return 0


def cli(argv):
    if argv[:1] == ["wrap"]:
        return wrap(argv[1:])
    if argv[:1] == ["runs"]:
        for tid, n, text in prompts(argv[1]):
            print(f"{tid}\t{n}\t{text}")
        return 0
    if argv[:1] == ["doc"]:
        return doc_main(argv[1:])
    return main(argv)


if __name__ == "__main__":
    sys.exit(cli(sys.argv[1:]))
