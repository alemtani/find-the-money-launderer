//! Reading HI-Small's files: rows that don't parse are refused with the file and line.

mod common;

use std::path::PathBuf;

use common::{config_text, data_dir, edited_data, replace_once, select_in, temp_dir};
use extract::{DataFiles, ExtractError};

/// Edits `file`, selects, and returns the refused file name and line.
fn bad_row(file: &str, from: &str, to: &str) -> (String, u64) {
    let dir = edited_data(file, |t| replace_once(&t, from, to));
    match select_in(&dir, &config_text()).unwrap_err() {
        ExtractError::BadRow { file, line, .. } => (
            file.file_name().unwrap().to_string_lossy().into_owned(),
            line,
        ),
        other => panic!("{other}"),
    }
}

const TRANS: &str = "HI-Small_Trans.csv";
const ACCOUNTS: &str = "HI-Small_accounts.csv";
const PATTERNS: &str = "HI-Small_Patterns.txt";

fn trans(line: u64) -> (String, u64) {
    (TRANS.to_string(), line)
}

#[test]
fn data_files_are_hi_smalls_names_in_the_directory() {
    let dir = PathBuf::from("/some/where");
    assert_eq!(
        DataFiles::in_dir(&dir),
        DataFiles {
            transactions: dir.join("HI-Small_Trans.csv"),
            accounts: dir.join("HI-Small_accounts.csv"),
            patterns: dir.join("HI-Small_Patterns.txt"),
        }
    );
}

#[test]
fn a_missing_file_is_refused_with_its_path() {
    let dir = temp_dir("missing");
    std::fs::copy(data_dir().join(ACCOUNTS), dir.join(ACCOUNTS)).unwrap();
    std::fs::copy(data_dir().join(PATTERNS), dir.join(PATTERNS)).unwrap();
    let err = select_in(&dir, &config_text()).unwrap_err();
    assert!(
        matches!(&err, ExtractError::Io { path, .. } if path == &dir.join(TRANS)),
        "{err}"
    );
}

#[test]
fn a_date_that_does_not_exist_is_refused() {
    assert_eq!(
        bad_row(TRANS, "2022/02/27 09:15", "2022/02/30 09:15"),
        trans(3)
    );
}

#[test]
fn an_unknown_receiving_currency_is_refused() {
    assert_eq!(bad_row(TRANS, "80.00,UK Pound", "80.00,Zorkmid"), trans(4));
}

#[test]
fn an_unknown_payment_currency_is_refused() {
    assert_eq!(
        bad_row(
            TRANS,
            "80.00,UK Pound,100.00,US Dollar",
            "80.00,UK Pound,100.00,Zorkmid"
        ),
        trans(4)
    );
}

#[test]
fn an_unknown_payment_format_is_refused() {
    assert_eq!(bad_row(TRANS, "Reinvestment,0", "Barter,0"), trans(5));
}

#[test]
fn a_label_other_than_0_or_1_is_refused() {
    assert_eq!(bad_row(TRANS, "Reinvestment,0", "Reinvestment,2"), trans(5));
}

#[test]
fn an_amount_paid_that_is_not_a_number_is_refused() {
    assert_eq!(
        bad_row(
            TRANS,
            "500.00,US Dollar,Reinvestment",
            "lots,US Dollar,Reinvestment"
        ),
        trans(5)
    );
}

#[test]
fn an_amount_received_that_is_not_a_number_is_refused() {
    assert_eq!(
        bad_row(TRANS, "1000000B2,500.00", "1000000B2,inf"),
        trans(5)
    );
}

#[test]
fn a_transaction_row_with_missing_columns_is_refused() {
    assert_eq!(bad_row(TRANS, "Reinvestment,0", "Reinvestment"), trans(5));
}

#[test]
fn an_accounts_row_with_missing_columns_is_refused() {
    assert_eq!(
        bad_row(ACCOUNTS, "20000000A,Sole Proprietorship #1", "20000000A"),
        (ACCOUNTS.to_string(), 2)
    );
}

#[test]
fn an_unknown_typology_is_refused() {
    assert_eq!(
        bad_row(
            PATTERNS,
            "BEGIN LAUNDERING ATTEMPT - CYCLE",
            "BEGIN LAUNDERING ATTEMPT - SPIRAL"
        ),
        (PATTERNS.to_string(), 18)
    );
}

#[test]
fn a_pattern_line_that_does_not_parse_is_refused() {
    assert_eq!(
        bad_row(PATTERNS, "390.00,US Dollar,ACH,1", "390.00,Zorkmid,ACH,1"),
        (PATTERNS.to_string(), 20)
    );
}

#[test]
fn a_pattern_line_before_any_begin_line_is_refused() {
    assert_eq!(
        bad_row(
            PATTERNS,
            "BEGIN LAUNDERING ATTEMPT - FAN-IN:  Max 2-degree Fan-In\n",
            ""
        ),
        (PATTERNS.to_string(), 1)
    );
}

/// A copy of the dataset with the bytes of `file` edited: for text that isn't UTF-8.
fn edited_bytes(file: &str, from: &[u8], to: &[u8]) -> PathBuf {
    let dir = edited_data(file, |t| t);
    let bytes = std::fs::read(dir.join(file)).unwrap();
    let at = bytes.windows(from.len()).position(|w| w == from).unwrap();
    let edited = [&bytes[..at], to, &bytes[at + from.len()..]].concat();
    std::fs::write(dir.join(file), edited).unwrap();
    dir
}

#[test]
fn a_transaction_row_that_is_not_utf8_is_refused_with_its_line() {
    let dir = edited_bytes(TRANS, b"Reinvestment", b"Reinvest\xffment");
    let err = select_in(&dir, &config_text()).unwrap_err();
    assert!(
        matches!(&err, ExtractError::BadRow { file, line: 5, .. } if file == &dir.join(TRANS)),
        "{err}"
    );
}

#[test]
fn a_patterns_file_that_is_not_utf8_is_refused() {
    let dir = edited_bytes(PATTERNS, b"CYCLE", b"CYC\xffLE");
    let err = select_in(&dir, &config_text()).unwrap_err();
    assert!(
        matches!(&err, ExtractError::Io { path, .. } if path == &dir.join(PATTERNS)),
        "{err}"
    );
}
