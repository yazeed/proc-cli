//! A word the person typed (a target, a name, a `--by` or `--in` value, a
//! path, a signal) is shown with its control characters written out
//! (`\x1b`), exactly as process data is: a word typed into a script must not be
//! able to recolour or move the terminal of whoever reads proc's message.
//!
//! Every word here holds an ESC and matches no process. Each command is a read
//! or a dry run, so nothing on the machine can be changed. `--json` keeps the
//! typed value untouched as data (`not_found`).

use assert_cmd::Command;
use serde_json::Value;

/// A typed word with a colour sequence in it
const TYPED: &str = "a\u{1b}[31mb";

/// The same word as proc writes it
const WRITTEN: &str = "a\\x1b[31mb";

fn run(args: &[&str]) -> (String, String, i32) {
    let output = Command::cargo_bin("proc")
        .unwrap()
        .env("NO_COLOR", "1")
        .args(args)
        .output()
        .unwrap();
    (
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap(),
        output.status.code().unwrap(),
    )
}

/// Both streams hold no ESC byte and the escaped word, and the exit code is
/// `code`
#[track_caller]
fn shows_the_word_escaped(args: &[&str], code: i32) {
    let (stdout, stderr, got) = run(args);
    let both = format!("{stdout}{stderr}");
    assert!(
        !both.contains('\u{1b}'),
        "{args:?} wrote a raw ESC: {both:?}"
    );
    assert!(
        both.contains(WRITTEN),
        "{args:?} did not write {WRITTEN}: {both:?}"
    );
    assert_eq!(got, code, "{args:?}: {both:?}");
}

#[test]
fn a_name_that_matches_nothing_is_escaped() {
    shows_the_word_escaped(&["ps", TYPED], 0);
    shows_the_word_escaped(&["list", TYPED], 0);
    shows_the_word_escaped(&["kill", TYPED, "--dry-run"], 2);
    shows_the_word_escaped(&["kill", "-9", TYPED, "--dry-run"], 2);
    shows_the_word_escaped(&["stop", TYPED, "--dry-run"], 2);
    // freeze is SIGSTOP, which Windows does not have
    #[cfg(unix)]
    shows_the_word_escaped(&["freeze", TYPED, "--dry-run"], 2);
    shows_the_word_escaped(&["info", TYPED], 2);
    shows_the_word_escaped(&["on", TYPED], 2);
    shows_the_word_escaped(&["by", TYPED], 2);
    shows_the_word_escaped(&["why", TYPED], 2);
    shows_the_word_escaped(&["tree", TYPED], 2);
    shows_the_word_escaped(&["tree", TYPED, "--ancestors"], 2);
    shows_the_word_escaped(&["wait", TYPED], 2);
}

#[test]
fn several_targets_that_match_nothing_are_escaped() {
    shows_the_word_escaped(&["kill", TYPED, TYPED, "--dry-run"], 2);
    shows_the_word_escaped(&["list", TYPED, "nosuchname99"], 0);
    shows_the_word_escaped(&["on", TYPED, "99999999"], 2);
}

#[test]
fn a_dir_that_does_not_exist_is_escaped() {
    let dir = format!("/nonexistent/{TYPED}");
    // `by` checks `--in` with the same resolve_in_dir and require_in_dir as
    // `list`, but only after its name matched a process, so it is not here: no
    // name is running on every machine the tests run on
    shows_the_word_escaped(&["list", "--in", &dir], 4);
    shows_the_word_escaped(&["kill", "nosuchname99", "--in", &dir, "--dry-run"], 4);
    shows_the_word_escaped(&["tree", "--in", &dir], 4);
    // Windows has no orphans command to reach the check
    #[cfg(unix)]
    shows_the_word_escaped(&["orphans", "--in", &dir], 4);
}

#[test]
fn a_file_that_does_not_exist_is_escaped() {
    let file = format!("/nonexistent/{TYPED}");
    shows_the_word_escaped(&["for", &file], 4);
}

/// `stop --signal` is refused on Windows before the value is read
#[cfg(unix)]
#[test]
fn a_signal_that_is_not_one_is_escaped() {
    shows_the_word_escaped(&["stop", "--signal", TYPED, "nosuchname99"], 4);
}

#[cfg(unix)]
#[test]
fn a_guard_value_that_rules_a_target_out_is_escaped() {
    // PID 1 always exists on Unix, so `--by` rules it out rather than missing it
    shows_the_word_escaped(&["kill", "1", "--by", TYPED, "--dry-run"], 2);
    shows_the_word_escaped(&["info", "1", "--by", TYPED], 2);
    shows_the_word_escaped(&["on", "1", "--by", TYPED], 2);
    shows_the_word_escaped(&["tree", "1", "--by", TYPED], 2);
}

#[cfg(unix)]
#[test]
fn a_missing_target_beside_a_found_one_is_escaped() {
    shows_the_word_escaped(&["info", "1", TYPED], 0);
    shows_the_word_escaped(&["on", "1", TYPED], 0);
    shows_the_word_escaped(&["list", "1", TYPED], 0);
    shows_the_word_escaped(&["why", "1", TYPED], 0);
}

#[test]
fn clap_echoing_a_typed_value_is_escaped_too() {
    // clap drops an ESC from a value it echoes but passes a carriage return,
    // which would send the cursor back to the start of the line
    let (_, stderr, code) = run(&["list", "--sort", "a\rb"]);
    assert_eq!(code, 4);
    assert!(!stderr.contains('\r'), "{stderr:?}");
    assert!(stderr.contains("a\\rb"), "{stderr:?}");
    let (stdout, _, code) = run(&["list", "--sort", "a\rb", "--json"]);
    assert_eq!(code, 4);
    let json: Value = serde_json::from_str(&stdout).expect("one JSON document");
    assert!(json["error"].as_str().unwrap().contains("a\\rb"), "{json}");
}

#[test]
fn json_keeps_the_typed_value_as_data() {
    let (stdout, _, code) = run(&["kill", TYPED, "--dry-run", "--json"]);
    assert_eq!(code, 2);
    let json: Value = serde_json::from_str(&stdout).expect("one JSON document");
    assert_eq!(json["not_found"], serde_json::json!([TYPED]));
    assert_eq!(json["reason"], "not_found");
    let error = json["error"].as_str().unwrap();
    assert!(
        error.contains(WRITTEN) && !error.contains('\u{1b}'),
        "{error:?}"
    );
}

#[test]
fn a_newline_in_a_typed_value_cannot_start_a_line_of_its_own() {
    // as the word is typed: "a", a newline, "b"
    let (_, stderr, code) = run(&["a\nb"]);
    assert_eq!(code, 4);
    assert!(stderr.contains("a\\nb"), "{stderr:?}");
    assert!(
        !stderr.lines().any(|line| line.starts_with("b'")),
        "{stderr:?}"
    );

    // a typed `Usage:` line cannot pass for clap's, and the JSON keeps it all
    let typed = "a\n\nUsage: fake";
    let (stdout, stderr, code) = run(&["list", "--status", typed]);
    assert_eq!(code, 4);
    assert!(
        !stderr.lines().any(|line| line == "Usage: fake"),
        "{stderr:?}"
    );
    let _ = stdout;
    // the same value written into the flag, `--status=…`
    let (_, stderr, code) = run(&["list", "--status=a\n\nUsage: fake"]);
    assert_eq!(code, 4);
    assert!(
        !stderr.lines().any(|line| line == "Usage: fake"),
        "{stderr:?}"
    );
    assert!(stderr.contains("a\\n\\nUsage: fake"), "{stderr:?}");
    let (stdout, _, code) = run(&["list", "--status", typed, "--json"]);
    assert_eq!(code, 4);
    let json: Value = serde_json::from_str(&stdout).expect("one JSON document");
    let error = json["error"].as_str().unwrap();
    assert!(error.contains("a\\n\\nUsage: fake"), "{error:?}");
}

/// A process that holds a file open: `sleep` with the file as its stdin, killed
/// and waited on when dropped
#[cfg(unix)]
struct Holder(std::process::Child);

#[cfg(unix)]
impl Drop for Holder {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// `proc for` on a file that exists echoes the typed path: written out too. The
/// file is in a temp directory that is removed when the test ends, and the
/// holder is a `sleep` of this test, killed and waited on at the end
#[cfg(unix)]
#[test]
fn a_file_that_exists_is_escaped_in_the_headline() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("f\u{1b}[31mg");
    let handle = std::fs::File::create(&file).unwrap();
    let mut holder = Holder(
        std::process::Command::new("sleep")
            .arg("60")
            .stdin(handle)
            .spawn()
            .unwrap(),
    );
    let path = file.to_str().unwrap();
    // `lsof` lists the holder once it has exec'd and holds the file
    let mut shown = None;
    for _ in 0..50 {
        let (stdout, stderr, code) = run(&["for", path]);
        if code == 0 {
            shown = Some(format!("{stdout}{stderr}"));
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    let shown = shown.expect("proc for found the holder within 5 seconds");
    assert!(!shown.contains('\u{1b}'), "{shown:?}");
    assert!(shown.contains("f\\x1b[31mg"), "{shown:?}");
    // the exact PID, stopped and checked
    let pid = holder.0.id();
    holder.0.kill().unwrap();
    holder.0.wait().unwrap();
    assert!(
        !std::process::Command::new("kill")
            .args(["-0", &pid.to_string()])
            .output()
            .unwrap()
            .status
            .success(),
        "the holder is gone"
    );
}
