//! The `scenario-baselines` command the admin repository's CI runs on every scenario file.
//! Expected picks are in `fixtures/scenarios/fixture/EXPECTED.md`, "Heuristic baselines".

mod common;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use common::{fixture_path, fixture_text};

fn run(args: &[&Path]) -> (Option<i32>, String) {
    let o: Output = Command::new(env!("CARGO_BIN_EXE_scenario-baselines"))
        .args(args)
        .output()
        .unwrap();
    (
        o.status.code(),
        String::from_utf8_lossy(&o.stdout).into_owned(),
    )
}

/// The fixture with `launderer` as its launderer, in a fresh temp directory.
fn with_launderer(launderer: &str) -> PathBuf {
    let text = fixture_text().replace(
        r#""launderer": "C""#,
        &format!(r#""launderer": "{launderer}""#),
    );
    copy(&format!("launderer-{launderer}"), &text)
}

fn copy(name: &str, text: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("scenario-baselines-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("v1.json");
    std::fs::write(&path, text).unwrap();
    path
}

fn errors(text: &str) -> Vec<&str> {
    text.lines().filter(|l| l.starts_with("::error")).collect()
}

#[test]
fn a_file_no_baseline_solves_passes() {
    let file = with_launderer("B");
    let (code, text) = run(&[&file]);
    assert_eq!(code, Some(0), "{text}");
    assert!(errors(&text).is_empty(), "{text}");
    assert!(text.contains(&format!("ok   {}", file.display())), "{text}");
}

#[test]
fn every_ranking_is_printed_with_its_top() {
    let file = with_launderer("B");
    let (_, text) = run(&[&file]);
    let f = file.display();
    for line in [
        format!("{f} day 2: highest volume: F"),
        format!("{f} day 2: most unique counterparties: C, D"),
        format!("{f} day 3: most foreign currency: E"),
        format!("{f} day 3: most one-off counterparties: C, D"),
    ] {
        assert!(
            text.lines().any(|l| l == line),
            "missing {line:?} in\n{text}"
        );
    }
    assert_eq!(
        text.lines().filter(|l| l.contains(" day ")).count(),
        10,
        "{text}"
    );
}

#[test]
fn a_launderer_at_the_top_fails_alone_or_tied() {
    let (code, text) = run(&[&fixture_path()]);
    assert_eq!(code, Some(1), "{text}");
    let f = fixture_path().display().to_string();
    assert_eq!(
        errors(&text),
        [
            format!(
                "::error file={f}::day 2: most unique counterparties picks the launderer (C), tied with D"
            ),
            format!("::error file={f}::day 3: most unique counterparties picks the launderer (C)"),
            format!(
                "::error file={f}::day 3: most one-off counterparties picks the launderer (C), tied with D"
            ),
        ]
    );
    assert!(!text.contains("ok "), "{text}");
}

#[test]
fn volume_and_cash_fail_when_they_pick_the_launderer() {
    let file = with_launderer("F");
    let (code, text) = run(&[&file]);
    assert_eq!(code, Some(1), "{text}");
    let hits: Vec<&str> = errors(&text)
        .iter()
        .map(|l| l.split("::").nth(2).unwrap())
        .collect();
    assert_eq!(
        hits,
        [
            "day 2: highest volume picks the launderer (F)",
            "day 2: most cash picks the launderer (F)",
            "day 3: highest volume picks the launderer (F)",
            "day 3: most cash picks the launderer (F)",
        ]
    );
}

#[test]
fn a_ranking_with_no_pick_says_so() {
    let text = fixture_text().replace(r#""format": "cash""#, r#""format": "ach""#);
    let file = copy("no-cash", &text);
    let (_, out) = run(&[&file]);
    let line = format!("{} day 2: most cash: no pick", file.display());
    assert!(out.lines().any(|l| l == line), "{out}");
}

#[test]
fn a_file_that_does_not_load_fails_and_the_rest_are_still_checked() {
    let bad = copy("bad", "{}");
    let good = with_launderer("B");
    let (code, text) = run(&[&bad, &good]);
    assert_eq!(code, Some(1), "{text}");
    assert!(
        text.contains(&format!("::error file={}::", bad.display())),
        "{text}"
    );
    assert!(text.contains(&format!("ok   {}", good.display())), "{text}");
}

#[test]
fn no_files_is_a_usage_error() {
    assert_eq!(run(&[]).0, Some(2));
}
