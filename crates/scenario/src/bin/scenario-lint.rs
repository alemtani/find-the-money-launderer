//! `scenario-lint FILE...`: parse and lint scenario files.
//!
//! The admin repository's CI runs this on every scenario file before it can be merged or
//! deployed (DESIGN.md §6.9). Problems are printed as GitHub Actions annotations. Exit codes:
//! 0 every file passed, 1 a file failed, 2 no files given.

use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let files: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    if files.is_empty() {
        eprintln!("usage: scenario-lint FILE...");
        return ExitCode::from(2);
    }
    let mut failed = false;
    for file in &files {
        let problems: Vec<String> = match scenario::load_file(file) {
            Err(e) => vec![e.to_string()],
            Ok(s) => scenario::lint(&s).iter().map(ToString::to_string).collect(),
        };
        if problems.is_empty() {
            println!("ok   {}", file.display());
        } else {
            failed = true;
            for p in problems {
                println!("::error file={}::{p}", file.display());
            }
        }
    }
    if failed {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}
