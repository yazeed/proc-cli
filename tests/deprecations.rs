//! The deprecation notes for the spellings the next major release changes:
//! `-n` of `watch`, `top` and `wait` (it becomes `--limit`), `ports -l` and
//! `list -p`/`ps -p`. Each prints one `note:` on stderr in human output only,
//! through the real binary. The comma-separated targets note has its own file
//! (`comma_notice.rs`), whose harness has no live process to aim at.
//!
//! Every command here reads or waits; the one process they name is a `sleep`
//! the test started, killed when the test ends.

use assert_cmd::Command;

fn run(args: &[&str]) -> (String, String) {
    let output = Command::cargo_bin("proc")
        .unwrap()
        .env("NO_COLOR", "1")
        .args(args)
        .output()
        .unwrap();
    (
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap(),
    )
}

/// The `note:` lines of a stderr text
fn notes(stderr: &str) -> Vec<&str> {
    stderr
        .lines()
        .filter(|line| line.starts_with("note:"))
        .collect()
}

const PORTS_NOTE: &str = "note: -l is --local here; the next major release stops using -l \
                          for it: write --local";

const PATH_NOTE: &str = "note: -p is --path (an executable path) here; the next major release \
                         stops using -p for it, and a --path that does not exist will exit 4, \
                         as --in does: write --path";

#[test]
fn ports_l_prints_the_note_and_ports_local_does_not() {
    let (_, stderr) = run(&["ports", "-l"]);
    assert_eq!(notes(&stderr), vec![PORTS_NOTE]);
    let (_, stderr) = run(&["ports", "--local"]);
    assert_eq!(notes(&stderr), Vec::<&str>::new());
}

#[test]
fn ports_l_with_json_prints_no_note() {
    let (_, stderr) = run(&["ports", "-l", "--json"]);
    assert_eq!(notes(&stderr), Vec::<&str>::new());
}

#[test]
fn in_ports_n_is_the_limit_so_only_the_l_note_is_printed() {
    let (_, stderr) = run(&["ports", "-l", "-n", "3"]);
    assert_eq!(notes(&stderr), vec![PORTS_NOTE]);
}

#[test]
fn list_p_and_ps_p_print_the_note_and_list_path_does_not() {
    let dir = std::env::temp_dir();
    let dir = dir.to_str().unwrap();
    for verb in ["list", "ps"] {
        let (_, stderr) = run(&[verb, "-p", dir]);
        assert_eq!(notes(&stderr), vec![PATH_NOTE], "{verb} -p");
    }
    let (_, stderr) = run(&["list", "--path", dir]);
    assert_eq!(notes(&stderr), Vec::<&str>::new());
    let (_, stderr) = run(&["list", "-p", dir, "--json"]);
    assert_eq!(notes(&stderr), Vec::<&str>::new());
}

#[test]
fn a_list_p_that_is_a_number_prints_only_the_pid_note() {
    // no file has a number this large for a name, so the PID note speaks for
    // the mistake and the deprecation note is not printed beside it
    for verb in ["list", "ps"] {
        let (_, stderr) = run(&[verb, "-p", "99999999"]);
        assert_eq!(
            notes(&stderr),
            vec!["note: -p is --path, an executable path; PID 99999999 is proc info 99999999"],
            "{verb} -p"
        );
    }
}

#[cfg(unix)]
mod with_a_process {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::process::{Child, Command as StdCommand, Stdio};

    fn interval_note(value: &str) -> String {
        format!(
            "note: -n is --interval here; it becomes --limit in the next major release, \
             as in list: write --interval {value}"
        )
    }

    /// A `sleep` child that is always killed when the test ends.
    struct Sleeper(Child);

    impl Sleeper {
        fn spawn() -> Self {
            Sleeper(StdCommand::new("sleep").arg("300").spawn().unwrap())
        }

        fn pid(&self) -> String {
            self.0.id().to_string()
        }
    }

    impl Drop for Sleeper {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    /// What `proc` wrote to stderr up to its first JSON frame. `watch --json`
    /// streams a frame per refresh and never ends by itself, so the test reads
    /// the first one, which comes after every note, and stops it
    fn stderr_of_the_first_frame(args: &[&str]) -> String {
        let mut child = StdCommand::new(assert_cmd::cargo::cargo_bin("proc"))
            .env("NO_COLOR", "1")
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut first = String::new();
        let read = BufReader::new(child.stdout.take().unwrap()).read_line(&mut first);
        child.kill().unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(read.unwrap() > 0, "no frame from proc {args:?}");
        String::from_utf8(output.stderr).unwrap()
    }

    #[test]
    fn watch_n_prints_one_note_with_the_users_own_value() {
        let sleeper = Sleeper::spawn();
        let pid = sleeper.pid();
        for args in [
            vec!["watch", &pid, "-n", "2"],
            vec!["watch", &pid, "-n2"],
            vec!["watch", &pid, "-vn", "2"],
            vec!["top", &pid, "-n", "2"],
        ] {
            let (_, stderr) = run(&args);
            assert_eq!(notes(&stderr), vec![interval_note("2")], "{args:?}");
        }
    }

    #[test]
    fn watch_without_the_short_spelling_prints_no_note() {
        let sleeper = Sleeper::spawn();
        let pid = sleeper.pid();
        let (_, stderr) = run(&["watch", &pid, "--interval", "2"]);
        assert_eq!(notes(&stderr), Vec::<&str>::new());
        // a stream, so its first frame is read and it is stopped
        for args in [
            vec!["watch", &pid, "-n", "2", "--json"],
            vec!["watch", &pid, "-n", "2", "-j"],
            vec!["top", "-n", "1", "-j"],
        ] {
            let stderr = stderr_of_the_first_frame(&args);
            assert_eq!(notes(&stderr), Vec::<&str>::new(), "{args:?}");
        }
    }

    #[test]
    fn wait_n_prints_the_note_with_its_own_value() {
        let sleeper = Sleeper::spawn();
        let pid = sleeper.pid();
        let (_, stderr) = run(&["wait", &pid, "-n", "1", "-t", "1"]);
        assert_eq!(notes(&stderr), vec![interval_note("1")]);
        let (_, stderr) = run(&["wait", &pid, "--interval", "1", "-t", "1"]);
        assert_eq!(notes(&stderr), Vec::<&str>::new());
    }

    #[test]
    fn after_a_double_dash_the_word_is_a_target_not_a_flag() {
        // `-n` after `--` names a process, and no process is called that
        let (_, stderr) = run(&["watch", "--", "-n"]);
        assert_eq!(notes(&stderr), Vec::<&str>::new());
    }
}
