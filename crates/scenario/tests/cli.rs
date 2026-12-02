//! The `scenario-lint` command the admin repository's CI runs on every scenario file before it
//! can be merged or deployed (DESIGN.md §6.9).

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn fixture_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/scenarios/fixture/v1.json")
}

fn run(args: &[&Path]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_scenario-lint"))
        .args(args)
        .output()
        .unwrap()
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

/// A copy of the fixture with `edit` applied to its JSON text, in a fresh temp directory.
fn broken_copy(name: &str, edit: impl FnOnce(String) -> String) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("scenario-lint-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("v1.json");
    let text = std::fs::read_to_string(fixture_path()).unwrap();
    std::fs::write(&path, edit(text)).unwrap();
    path
}

#[test]
fn a_clean_file_passes() {
    let out = run(&[&fixture_path()]);
    assert!(out.status.success(), "{}", stdout(&out));
    assert!(stdout(&out).contains("ok"), "{}", stdout(&out));
}

#[test]
fn a_file_with_a_lint_problem_fails_and_names_it() {
    let bad = broken_copy("lint", |t| {
        t.replace(r#""cash_out_txn": "t36""#, r#""cash_out_txn": "t99""#)
    });
    let out = run(&[&bad]);
    assert_eq!(out.status.code(), Some(1));
    let text = stdout(&out);
    // A GitHub Actions annotation on the file, naming the problem.
    assert!(
        text.contains(&format!("::error file={}::", bad.display())),
        "{text}"
    );
    assert!(text.contains("t99"), "{text}");
}

#[test]
fn a_file_that_does_not_parse_fails() {
    let bad = broken_copy("format", |t| {
        t.replace(r#""format_version": 1"#, r#""format_version": 7"#)
    });
    let out = run(&[&bad]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        stdout(&out).contains("format version 7"),
        "{}",
        stdout(&out)
    );
}

#[test]
fn a_missing_file_fails() {
    let out = run(&[Path::new("/no/such/v1.json")]);
    assert_eq!(out.status.code(), Some(1));
}

#[test]
fn every_file_is_checked_even_after_a_failure() {
    let bad = broken_copy("many", |t| {
        t.replace(r#""max_sars": 2"#, r#""max_sars": 0"#)
    });
    let out = run(&[&bad, &fixture_path()]);
    assert_eq!(out.status.code(), Some(1));
    let text = stdout(&out);
    assert!(text.contains("::error"), "{text}");
    assert!(
        text.contains(&format!("ok   {}", fixture_path().display())),
        "{text}"
    );
}

#[test]
fn no_files_is_a_usage_error() {
    let out = run(&[]);
    assert_eq!(out.status.code(), Some(2));
}
