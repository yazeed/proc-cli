"""Self-test for first_try_report.py (uv run python -m unittest scripts/test_first_try_report.py)"""

import io
import json
import os
import re
import subprocess
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import first_try_report as ftr  # noqa: E402

TASKS_FILE = Path(__file__).resolve().parent / "first-try-tasks.json"
DOC_FILE = Path(__file__).resolve().parent.parent / "skills" / "proc-cli" / "first-try.md"

KILL_PORT = [r"^proc (kill|k) (\S+ )*:3000( |$)"]


def entry(run, args, code, tip=None):
    return {"run": run, "args": args, "exit": code, "tip": tip}


class Attempts(unittest.TestCase):
    def test_second_command_is_the_first_correct(self):
        log = [
            entry("a", ["kill", "3000", "--dry-run"], 2, "Try: proc kill :3000"),
            entry("a", ["kill", ":3000", "--dry-run"], 0),
        ]
        self.assertEqual(ftr.attempts(log, KILL_PORT), 2)
        self.assertEqual(ftr.followed_wrong_tips(log, KILL_PORT), 0)
        self.assertFalse(ftr.read_help(log))

    def test_no_correct_command_is_none_not_zero(self):
        log = [entry("c", ["kill", "3000"], 2, None)]
        self.assertIsNone(ftr.attempts(log, KILL_PORT))
        self.assertIsNone(ftr.attempts([], KILL_PORT))

    def test_an_accepted_command_that_failed_is_not_correct(self):
        log = [entry("a", ["kill", ":3000"], 2, None), entry("a", ["kill", ":3000"], 0)]
        self.assertEqual(ftr.attempts(log, KILL_PORT), 2)

    def test_following_a_tip_into_a_wrong_command_is_counted(self):
        log = [
            entry("b", ["list", "3000"], 2, "Try: proc ports"),
            entry("b", ["ports"], 0),
            entry("b", ["kill", "3000"], 2, None),
        ]
        # `proc ports` was the tip's command and is not accepted for this task
        self.assertEqual(ftr.followed_wrong_tips(log, KILL_PORT), 1)

    def test_following_a_tip_into_a_correct_command_is_not_counted(self):
        log = [
            entry("a", ["kill", "3000"], 2, "Try: proc kill :3000 to stop it"),
            entry("a", ["kill", ":3000"], 0),
        ]
        self.assertEqual(ftr.followed_wrong_tips(log, KILL_PORT), 0)

    def test_a_tip_that_is_not_a_command_is_never_followed(self):
        log = [
            entry("a", ["kill"], 2, "Try: sudo proc <command>"),
            entry("a", ["kill", "sudo"], 2),
        ]
        self.assertEqual(ftr.followed_wrong_tips(log, KILL_PORT), 0)

    def test_help_is_read(self):
        self.assertTrue(ftr.read_help([entry("d", ["kill", "--help"], 0)]))
        self.assertTrue(ftr.read_help([entry("d", ["help", "kill"], 0)]))
        self.assertTrue(ftr.read_help([entry("d", ["kill", "-h"], 0)]))
        self.assertFalse(ftr.read_help([entry("d", ["kill", ":3000"], 0)]))

    def test_tip_command(self):
        self.assertEqual(ftr.tip_command("Try: proc list to list all processes"), "list")
        self.assertEqual(ftr.tip_command("Try: proc by serve --cmd to see them"), "by serve --cmd")
        self.assertEqual(ftr.tip_command("Try: proc ports"), "ports")
        self.assertIsNone(ftr.tip_command("Try: sudo proc <command>"))
        self.assertIsNone(ftr.tip_command(None))


class Safety(unittest.TestCase):
    """No trial run may act on a real process: destructive verbs get --dry-run."""

    def test_destructive_verbs_get_dry_run(self):
        for verb in ["kill", "k", "stop", "s", "free", "freeze", "thaw", "unstick", "u"]:
            self.assertEqual(
                ftr.safe_args([verb, ":3000", "--yes"]), [verb, ":3000", "--yes", "--dry-run"], verb
            )

    def test_orphans_and_stuck_only_with_kill(self):
        for verb in ["orphans", "o", "stuck", "x"]:
            self.assertEqual(ftr.safe_args([verb]), [verb], verb)
            self.assertEqual(ftr.safe_args([verb, "--json"]), [verb, "--json"], verb)
            self.assertEqual(ftr.safe_args([verb, "--kill"]), [verb, "--kill", "--dry-run"], verb)
            self.assertEqual(ftr.safe_args([verb, "-k", "-y"]), [verb, "-k", "-y", "--dry-run"], verb)
            self.assertEqual(ftr.safe_args([verb, "-ky"]), [verb, "-ky", "--dry-run"], verb)

    def test_read_only_verbs_are_untouched(self):
        for args in [["list"], ["ports"], ["on", ":3000"], ["tree", "1"], ["for", "x"], ["--help"], []]:
            self.assertEqual(ftr.safe_args(args), args)

    def test_existing_dry_run_is_not_doubled(self):
        self.assertEqual(ftr.safe_args(["kill", ":3000", "--dry-run"]), ["kill", ":3000", "--dry-run"])

    def test_help_requests_are_not_given_dry_run(self):
        self.assertEqual(ftr.safe_args(["kill", "--help"]), ["kill", "--help"])

    def test_every_destructive_verb_in_the_cli_is_covered(self):
        # Every command with a --dry-run flag in src/commands must be in the
        # table, or a trial run could act on a real process.
        cmds = Path(__file__).resolve().parent.parent / "src" / "commands"
        with_dry_run = set()
        for f in cmds.glob("*.rs"):
            if re.search(r"\bpub dry_run: bool|^\s+dry_run: bool", f.read_text(), re.M):
                with_dry_run.add(f.stem)
        covered = set(ftr.ALWAYS_DRY_RUN_VERBS.values()) | set(ftr.KILL_FLAG_VERBS.values())
        self.assertEqual(with_dry_run - covered, set(), "a command with --dry-run is not guarded")

    def test_the_logged_args_are_the_ones_the_agent_typed(self):
        with tempfile.TemporaryDirectory() as d:
            log = Path(d) / "log.jsonl"
            fake = Path(d) / "real"
            fake.write_text('#!/bin/sh\necho "$@"\nexit 0\n')
            fake.chmod(0o755)
            env = {"FIRST_TRY_REAL": str(fake), "FIRST_TRY_LOG": str(log), "FIRST_TRY_RUN": "x-t-1"}
            old = {k: os.environ.get(k) for k in env}
            os.environ.update(env)
            out = io.StringIO()
            try:
                with redirect_stdout(out):
                    code = ftr.wrap(["kill", ":3000", "--yes"])
            finally:
                for k, v in old.items():
                    if v is None:
                        del os.environ[k]
                    else:
                        os.environ[k] = v
            self.assertEqual(code, 0)
            self.assertEqual(out.getvalue().strip(), "kill :3000 --yes --dry-run")
            rec = json.loads(log.read_text())
            self.assertEqual(rec["args"], ["kill", ":3000", "--yes"])
            self.assertEqual(rec["run"], "x-t-1")
            self.assertEqual(rec["exit"], 0)

    def test_a_call_piped_into_head_is_still_logged(self):
        # `proc list | head` closes the pipe before the wrapper has written all
        # of proc's output; the call must be logged all the same (it was not:
        # the write raised BrokenPipeError before the log line)
        with tempfile.TemporaryDirectory() as d:
            log = Path(d) / "log.jsonl"
            fake = Path(d) / "real"
            fake.write_text('#!/bin/sh\ni=0\nwhile [ $i -lt 20000 ]; do echo "row $i"; i=$((i+1)); done\n')
            fake.chmod(0o755)
            env = dict(os.environ, FIRST_TRY_REAL=str(fake), FIRST_TRY_LOG=str(log), FIRST_TRY_RUN="x-t-1")
            script = Path(__file__).with_name("first_try_report.py")
            wrapper = subprocess.Popen(
                [sys.executable, "-I", str(script), "wrap", "list"],
                stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=env,
            )
            wrapper.stdout.readline()
            wrapper.stdout.close()
            wrapper.wait(timeout=30)
            stderr = wrapper.stderr.read()
            wrapper.stderr.close()
            self.assertNotIn(b"Traceback", stderr)
            rec = json.loads(log.read_text())
            self.assertEqual(rec["args"], ["list"])
            self.assertEqual(rec["exit"], 0)


class DryRunNote(unittest.TestCase):
    def run_wrap(self, args):
        with tempfile.TemporaryDirectory() as d:
            fake = Path(d) / "real"
            fake.write_text('#!/bin/sh\necho "out $@"\necho "err" >&2\nexit 3\n')
            fake.chmod(0o755)
            env = {"FIRST_TRY_REAL": str(fake), "FIRST_TRY_LOG": str(Path(d) / "log.jsonl"), "FIRST_TRY_RUN": "x-t-1"}
            old = {k: os.environ.get(k) for k in env}
            os.environ.update(env)
            out, err = io.StringIO(), io.StringIO()
            try:
                with redirect_stdout(out), redirect_stderr(err):
                    code = ftr.wrap(args)
            finally:
                for k, v in old.items():
                    if v is None:
                        del os.environ[k]
                    else:
                        os.environ[k] = v
            rec = json.loads((Path(d) / "log.jsonl").read_text())
        return code, out.getvalue(), err.getvalue(), rec

    def test_an_added_dry_run_is_announced_after_the_output(self):
        code, out, err, rec = self.run_wrap(["kill", ":3000", "--yes"])
        self.assertEqual(code, 3)  # the binary's exit code is kept
        self.assertTrue(err.startswith("err\n"))
        self.assertEqual(err.splitlines()[-1], ftr.DRY_RUN_NOTE)
        self.assertIn("dry run on purpose", ftr.DRY_RUN_NOTE)
        self.assertEqual(rec["args"], ["kill", ":3000", "--yes"])
        self.assertNotIn("first-try harness", json.dumps(rec))

    def test_a_typed_dry_run_or_a_read_only_call_gets_no_note(self):
        for args in (["kill", ":3000", "--dry-run"], ["list"], ["kill", "--help"]):
            code, out, err, rec = self.run_wrap(args)
            self.assertEqual(err, "err\n", args)


class Tasks(unittest.TestCase):
    def test_twelve_tasks_three_paraphrases_and_valid_regexes(self):
        data = json.loads(TASKS_FILE.read_text())
        self.assertEqual(len(data["tasks"]), 12)
        ids = [t["id"] for t in data["tasks"]]
        self.assertEqual(len(set(ids)), 12)
        for t in data["tasks"]:
            self.assertEqual(len(t["paraphrases"]), 3, t["id"])
            self.assertTrue(t["accepted"], t["id"])
            for rx in t["accepted"]:
                re.compile(rx)

    def test_the_documented_commands_are_accepted_and_their_neighbours_are_not(self):
        tasks = {t["id"]: t["accepted"] for t in ftr.load_tasks(TASKS_FILE)}
        ok = {
            "kill-port": ["kill :3000 --yes", "free :3000", "stop :3000"],
            "what-on-port": ["on :3000", ": :3000", ":3000"],
            "list-all": ["list", "ps --json"],
            "stop-name": ["stop sleeper", "kill sleeper --dry-run"],
            "hup-pid": ["stop 123 --signal HUP", "stop 123 -S SIGHUP", "stop --signal=HUP 123"],
            "force-kill-pid": ["kill 123", "k 123"],
            "listening-ports": ["ports", "p"],
            "in-dir": ["in .", "list --in"],
            "top-cpu": ["list --sort cpu --limit 5", "list -s cpu -n 5"],
            "pause-resume": ["freeze 123", "thaw 123"],
            "file-open": ["for ./sleeper", "f /tmp/x/sleeper"],
            "tree-pid": ["tree 123", "t 123"],
        }
        bad = {
            "kill-port": ["kill 3000", "on :3000"],
            "what-on-port": ["kill :3000", "ports"],
            "list-all": ["list node", "ports"],
            "stop-name": ["stop node", "ports"],
            "hup-pid": ["stop 123", "stop 123 --signal KILL"],
            "force-kill-pid": ["kill sleeper", "stop 123"],
            "listening-ports": ["list", "on :3000"],
            "in-dir": ["list", "on ."],
            "top-cpu": ["list --sort cpu --limit 10", "list"],
            "pause-resume": ["freeze sleeper", "list"],
            "file-open": ["for ./other", "list"],
            "tree-pid": ["tree", "list 123"],
        }
        for tid, cmds in ok.items():
            for c in cmds:
                self.assertTrue(ftr.is_accepted("proc " + c, tasks[tid]), (tid, c))
        for tid, cmds in bad.items():
            for c in cmds:
                self.assertFalse(ftr.is_accepted("proc " + c, tasks[tid]), (tid, c))

    def test_the_doc_shows_the_tasks_file(self):
        self.assertEqual(ftr.doc_check(DOC_FILE, TASKS_FILE), [], "run: first_try_report.py doc --write")


class Report(unittest.TestCase):
    def test_report_prints_the_measures_and_the_usage(self):
        tasks = [
            {"id": "kill-port", "accepted": KILL_PORT, "paraphrases": ["x"], "title": "t", "plain": "p"},
        ]
        log = [
            entry("haiku-kill-port-1", ["kill", "3000", "--dry-run"], 2, "Try: proc kill :3000"),
            entry("haiku-kill-port-1", ["kill", ":3000", "--dry-run"], 0),
            entry("haiku-kill-port-2", ["kill", "--help"], 0),
        ]
        results = {
            "haiku-kill-port-1": {
                "usage": {
                    "input_tokens": 10,
                    "output_tokens": 20,
                    "cache_read_input_tokens": 300,
                    "cache_creation_input_tokens": 40,
                },
                "total_cost_usd": 0.5,
                "duration_ms": 1500,
                "num_turns": 3,
            }
        }
        with tempfile.TemporaryDirectory() as d:
            lp = Path(d) / "log.jsonl"
            lp.write_text("".join(json.dumps(e) + "\n" for e in log))
            tp = Path(d) / "tasks.json"
            tp.write_text(json.dumps({"preamble": "", "tasks": tasks}))
            rd = Path(d) / "results"
            rd.mkdir()
            for k, v in results.items():
                (rd / (k + ".json")).write_text(json.dumps(v))
            out = io.StringIO()
            with redirect_stdout(out):
                code = ftr.main([str(lp), str(tp), "--results", str(rd)])
            text = out.getvalue()
        self.assertEqual(code, 0)
        rows = {l.split("\t")[0]: l.split("\t") for l in text.splitlines() if l.startswith("haiku-")}
        r1 = rows["haiku-kill-port-1"]
        self.assertEqual(r1[5], "2")  # attempts_to_first_correct
        self.assertEqual(r1[6], "False")  # read_help
        self.assertEqual(r1[7], "0")  # followed_wrong_tips
        self.assertEqual(r1[8:15], ["10", "20", "300", "40", "0.5000", "1500", "3"])
        self.assertEqual(r1[15], "0")  # dropped_attempts
        r2 = rows["haiku-kill-port-2"]
        self.assertEqual(r2[5], "none")
        self.assertEqual(r2[6], "True")
        self.assertIn("TOTAL", text)
        self.assertIn("kill-port", text.split("# per task")[1])
        self.assertIn("# refused", text)


class Attempts_(unittest.TestCase):
    def test_only_the_last_attempt_of_a_rerun_run_counts(self):
        def e(att, args, code, tip=None):
            return {"run": "haiku-kill-port-1", "attempt": att, "args": args, "exit": code, "tip": tip}

        log = [
            e("a1", ["kill", ":3000"], 0),  # a dead attempt that had found it at once
            e("a1", ["kill", "--help"], 0),
            e("a2", ["kill", "3000"], 2, "Try: proc ports"),
            e("a2", ["ports"], 0),
            e("a2", ["kill", ":3000"], 0),
        ]
        kept, dropped = ftr.last_attempt(log)
        self.assertEqual(dropped, 1)
        self.assertEqual(len(kept), 3)
        self.assertEqual(ftr.attempts(kept, KILL_PORT), 3)
        self.assertFalse(ftr.read_help(kept))
        self.assertEqual(ftr.last_attempt([]), ([], 0))

    def test_lines_without_an_attempt_id_are_one_attempt(self):
        log = [entry("a", ["list"], 0), entry("a", ["ports"], 0)]
        self.assertEqual(ftr.last_attempt(log), (log, 0))

    def test_the_report_counts_the_last_attempt_and_says_what_it_dropped(self):
        rows = [
            {"run": "haiku-kill-port-1", "attempt": "a1", "args": ["kill", ":3000"], "exit": 0, "tip": None},
            {"run": "haiku-kill-port-1", "attempt": "a2", "args": ["kill", "3000"], "exit": 2, "tip": None},
            {"run": "haiku-kill-port-1", "attempt": "a2", "args": ["kill", ":3000"], "exit": 0, "tip": None},
        ]
        with tempfile.TemporaryDirectory() as d:
            lp = Path(d) / "log.jsonl"
            lp.write_text("".join(json.dumps(r) + "\n" for r in rows))
            tp = Path(d) / "tasks.json"
            tp.write_text(json.dumps({"preamble": "", "tasks": [
                {"id": "kill-port", "accepted": KILL_PORT, "paraphrases": ["x"], "title": "t", "plain": "p"}]}))
            out = io.StringIO()
            with redirect_stdout(out):
                ftr.main([str(lp), str(tp)])
        text = out.getvalue()
        row = [l.split("\t") for l in text.splitlines() if l.startswith("haiku-")][0]
        self.assertEqual((row[4], row[5], row[15]), ("2", "2", "1"))
        self.assertIn("# dropped 1 earlier attempt", text)


if __name__ == "__main__":
    unittest.main()
