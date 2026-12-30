//! What the repository may say about the machines it is worked on, and how
//! the CHANGELOG is written (CLAUDE.md, "Nothing from a maintainer's machine"
//! and "Writing the CHANGELOG").
//!
//! Every tracked text file is read. A maintainer's own names (other projects,
//! clients, the machine's name) can't be listed here without leaking them, so
//! each maintainer keeps them, one per line, in the gitignored
//! `.scratch/private-patterns.txt`, which the test reads when it exists.

mod skip;

use std::path::Path;
use std::process::Command;

/// Home folder names that are generic: examples, test data and CI runners.
const GENERIC_HOMES: &[&str] = &[
    "dev",
    "user",
    "you",
    "someone",
    "deploy",
    "proc",
    "runner",
    "runneradmin",
    "RUNNER",
];

/// The one personal address packaging requires (Cargo's `authors`, Debian's
/// `Maintainer`, FreeBSD's `MAINTAINER`).
const CONTACT_ADDRESS: &str = "me@yazeed.com";

/// Domains reserved for examples (RFC 2606) and GitHub's no-reply addresses.
const EXAMPLE_DOMAINS: &[&str] = &[
    "example.com",
    "example.org",
    "example.net",
    "users.noreply.github.com",
];

/// Private addresses already used as examples. A new example uses the
/// documentation ranges (RFC 5737: 192.0.2.x, 198.51.100.x, 203.0.113.x),
/// which aren't private, so no machine's own address can pass for one.
const EXAMPLE_PRIVATE_ADDRESSES: &[&str] = &[
    "10.0.0.0",
    "10.0.0.5",
    "10.0.0.7",
    "10.0.0.8",
    "192.168.1.5",
    "192.168.1.9",
    "192.168.1.20",
    "192.168.100.200",
];

/// The oldest release whose CHANGELOG section follows "Writing the
/// CHANGELOG". Move it down as older sections are rewritten.
const OLDEST_REWRITTEN: &str = "2.6.0";

/// This file names the patterns it looks for, so it isn't read.
const THIS_FILE: &str = "tests/repo_hygiene.rs";

fn repo_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// Tracked files, or `None` outside a git checkout (a crate unpacked from
/// crates.io), where there is nothing of a maintainer's to check.
fn tracked_files() -> Option<Vec<String>> {
    let out = Command::new("git")
        .args(["ls-files", "-z"])
        .current_dir(repo_root())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(
        String::from_utf8_lossy(&out.stdout)
            .split('\0')
            .filter(|f| !f.is_empty() && *f != THIS_FILE)
            .map(String::from)
            .collect(),
    )
}

fn is_name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-')
}

/// `/Users/<name>`, `/home/<name>` and `C:\Users\<name>` with a name that
/// isn't generic. A placeholder (`<user>`, `$USER`, `{name}`) passes.
fn home_folders(line: &str) -> Vec<String> {
    let mut found = Vec::new();
    for prefix in ["/Users/", "/home/", "\\Users\\"] {
        let mut from = 0;
        while let Some(at) = line[from..].find(prefix) {
            let start = from + at;
            from = start + prefix.len();
            // Part of a longer path ("/no/such/home/for"): not a home folder.
            let before = line[..start].chars().next_back();
            if before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '/' || c == '_') {
                continue;
            }
            let name: String = line[from..]
                .chars()
                .take_while(|c| is_name_char(*c))
                .collect();
            if name.is_empty() || GENERIC_HOMES.contains(&name.as_str()) {
                continue;
            }
            found.push(format!("{prefix}{name}"));
        }
    }
    found
}

/// Email addresses other than the contact address and example domains.
fn email_addresses(line: &str) -> Vec<String> {
    let is_local = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '%' | '+' | '-');
    let is_domain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-');
    let mut found = Vec::new();
    for (at, _) in line.match_indices('@') {
        let local: String = line[..at]
            .chars()
            .rev()
            .take_while(|c| is_local(*c))
            .collect();
        let local: String = local.chars().rev().collect();
        let domain: String = line[at + 1..]
            .chars()
            .take_while(|c| is_domain(*c))
            .collect();
        let domain = domain.trim_end_matches('.');
        let tld = domain.rsplit('.').next().unwrap_or("");
        let is_address = !local.is_empty()
            && domain.contains('.')
            && tld.len() >= 2
            && tld.chars().all(|c| c.is_ascii_alphabetic());
        if !is_address {
            continue;
        }
        let address = format!("{local}@{domain}");
        let example = EXAMPLE_DOMAINS
            .iter()
            .any(|d| domain == *d || domain.ends_with(&format!(".{d}")));
        if address != CONTACT_ADDRESS && !example {
            found.push(address);
        }
    }
    found
}

/// IPv4 addresses in the private ranges (10/8, 172.16/12, 192.168/16).
fn private_addresses(line: &str) -> Vec<String> {
    line.split(|c: char| !(c.is_ascii_digit() || c == '.'))
        .map(|t| t.trim_matches('.'))
        .filter_map(|t| {
            let parts: Vec<u32> = t
                .split('.')
                .map(|p| p.parse().ok())
                .collect::<Option<_>>()?;
            if parts.len() != 4 || parts.iter().any(|p| *p > 255) {
                return None;
            }
            let private = parts[0] == 10
                || (parts[0] == 172 && (16..=31).contains(&parts[1]))
                || (parts[0] == 192 && parts[1] == 168);
            (private && !EXAMPLE_PRIVATE_ADDRESSES.contains(&t)).then(|| t.to_string())
        })
        .collect()
}

/// Machine names, and temp or session folders that hold a real machine's
/// random part (`/var/folders/..` and `/private/tmp/…` as placeholders pass).
fn machine_details(line: &str) -> Vec<String> {
    let mut found = Vec::new();
    for name in ["-MacBook", "s-MacBook", "-iMac", "-Mac-mini", "-Mac-Studio"] {
        if line.contains(name) {
            found.push(name.to_string());
        }
    }
    let mut from = 0;
    while let Some(at) = line[from..].find("/var/folders/") {
        let start = from + at + "/var/folders/".len();
        from = start;
        if !line[start..].starts_with("..") && !line[start..].starts_with('…') {
            found.push("/var/folders/<a machine's folder>".to_string());
        }
    }
    for session in [concat!("claude", "-50"), concat!("/private/tmp/", "claude")] {
        if line.contains(session) {
            found.push(session.to_string());
        }
    }
    found
}

fn private_patterns() -> Vec<String> {
    std::fs::read_to_string(repo_root().join(".scratch/private-patterns.txt"))
        .map(|text| {
            text.lines()
                .map(|l| l.trim().to_lowercase())
                .filter(|l| !l.is_empty() && !l.starts_with('#'))
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn nothing_from_a_maintainers_machine_is_tracked() {
    let Some(files) = tracked_files() else {
        skip::skipped("not a git checkout, so there are no tracked files to read");
        return;
    };
    let own = private_patterns();
    let mut problems = Vec::new();
    for file in &files {
        // Binary files (icons, the demo) don't read as text and are skipped.
        let Ok(text) = std::fs::read_to_string(repo_root().join(file)) else {
            continue;
        };
        for (n, line) in text.lines().enumerate() {
            let lower = line.to_lowercase();
            let mut hits = home_folders(line);
            hits.extend(email_addresses(line));
            hits.extend(private_addresses(line));
            hits.extend(machine_details(line));
            hits.extend(
                own.iter()
                    .filter(|p| lower.contains(p.as_str()))
                    .map(|p| format!("private pattern {p:?}")),
            );
            for hit in hits {
                problems.push(format!("{file}:{}: {hit}", n + 1));
            }
        }
    }
    assert!(
        problems.is_empty(),
        "details from a maintainer's machine are tracked (use generic names: the user `dev`, \
         `/Users/dev`, `/home/dev`, a project `my-app`, `example.com`):\n{}",
        problems.join("\n")
    );
}

/// The `[Unreleased]` section and every release down to `OLDEST_REWRITTEN`.
fn rewritten_sections(changelog: &str) -> Vec<(usize, &str)> {
    let mut lines = Vec::new();
    let mut inside = false;
    let mut passed_oldest = false;
    for (n, line) in changelog.lines().enumerate() {
        if line.starts_with("## [") {
            if passed_oldest {
                break;
            }
            inside = true;
            passed_oldest = line.starts_with(&format!("## [{OLDEST_REWRITTEN}]"));
            continue;
        }
        if inside {
            lines.push((n + 1, line));
        }
    }
    lines
}

/// Words that describe how a change was made, not what a reader gets.
const MAINTAINER_WORDS: &[&str] = &[
    "Dependabot",
    "runner",
    "Runner",
    "workflow",
    ".github/",
    "pull request",
    "attempt",
    " CI ",
    " CI,",
    " CI.",
    " CI's",
    "(CI",
];

/// Another repository's issue or pull request (`owner/repo#123`).
fn other_repository_reference(line: &str) -> Option<String> {
    line.split(|c: char| c.is_whitespace() || matches!(c, '(' | ')' | ',' | ';' | '`'))
        .find(|t| {
            let Some((repo, number)) = t.split_once('#') else {
                return false;
            };
            repo.contains('/')
                && !repo.contains(':')
                && number.chars().next().is_some_and(|c| c.is_ascii_digit())
        })
        .map(String::from)
}

#[test]
fn changelog_entries_are_written_for_people_who_use_proc_cli() {
    let changelog = std::fs::read_to_string(repo_root().join("CHANGELOG.md")).unwrap();
    assert!(
        changelog.contains(&format!("## [{OLDEST_REWRITTEN}]")),
        "CHANGELOG.md has no section for {OLDEST_REWRITTEN}"
    );
    let mut problems = Vec::new();
    for (n, line) in rewritten_sections(&changelog) {
        for word in MAINTAINER_WORDS {
            if line.contains(word) {
                problems.push(format!("CHANGELOG.md:{n}: {word:?}"));
            }
        }
        if let Some(reference) = other_repository_reference(line) {
            problems.push(format!("CHANGELOG.md:{n}: {reference}"));
        }
    }
    assert!(
        problems.is_empty(),
        "CHANGELOG entries say how a change was made, not what a reader gets (CLAUDE.md, \
         \"Writing the CHANGELOG\"):\n{}",
        problems.join("\n")
    );
}

#[test]
fn the_checks_catch_what_they_are_for() {
    // Known positives, so a check that finds nothing has been shown to find something.
    assert_eq!(home_folders("cwd /Users/alice/src"), vec!["/Users/alice"]);
    assert_eq!(home_folders(r"C:\Users\alice\app"), vec![r"\Users\alice"]);
    assert!(home_folders("/Users/dev/my-app and /home/dev").is_empty());
    assert!(home_folders("/no/such/home/for/proc and /Users/<user>").is_empty());
    assert_eq!(
        email_addresses("mail alice@company.io now"),
        vec!["alice@company.io"]
    );
    assert!(email_addresses("me@yazeed.com, a@example.com, @NixOS/bot").is_empty());
    assert_eq!(
        private_addresses("from 192.168.1.42:5000"),
        vec!["192.168.1.42"]
    );
    assert!(private_addresses("from 192.168.1.20 and 192.0.2.7").is_empty());
    assert!(private_addresses("127.0.0.1, macOS 10.15.7, 8.8.8.8").is_empty());
    assert_eq!(machine_details("on Alices-MacBook-Pro").len(), 2);
    assert_eq!(machine_details("/var/folders/x7/abc/T/").len(), 1);
    assert!(machine_details("/var/folders/.. and /private/tmp/…/srv").is_empty());
    assert_eq!(
        other_repository_reference("merged microsoft/winget-pkgs#469298 today").as_deref(),
        Some("microsoft/winget-pkgs#469298")
    );
    assert!(other_repository_reference("(#31) and https://x.org/a#b").is_none());
}
