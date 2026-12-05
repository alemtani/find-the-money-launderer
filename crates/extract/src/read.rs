//! Reading HI-Small's three files into rows. No selection happens here.

use std::fs::File;
use std::path::Path;

use scenario::{Currency, PaymentFormat, Typology};

use crate::ExtractError;
use crate::hi_small::{Timestamp, currency, normalize_bank, payment_format, typology};
use crate::select::DatasetAccount;

/// One transaction line, from the transactions file or the patterns file.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Row {
    pub(crate) at: Timestamp,
    pub(crate) from: DatasetAccount,
    pub(crate) to: DatasetAccount,
    pub(crate) amount_received: f64,
    pub(crate) currency_received: Currency,
    pub(crate) amount_paid: f64,
    pub(crate) currency_paid: Currency,
    pub(crate) format: PaymentFormat,
    pub(crate) laundering: bool,
}

/// Everything that identifies a transaction line except its label: how a patterns-file line
/// finds its rows in the transactions file.
pub(crate) type RowKey = (
    Timestamp,
    DatasetAccount,
    DatasetAccount,
    u64,
    Currency,
    u64,
    Currency,
    PaymentFormat,
);

impl Row {
    /// Parses HI-Small's eleven transaction columns.
    fn parse(fields: &[&str]) -> Result<Self, String> {
        let [
            at,
            from_bank,
            from,
            to_bank,
            to,
            received,
            cur_r,
            paid,
            cur_p,
            format,
            label,
        ] = fields
        else {
            return Err(format!("expected 11 columns, found {}", fields.len()));
        };
        let account = |bank: &str, account: &str| DatasetAccount {
            bank: normalize_bank(bank),
            account: account.to_string(),
        };
        Ok(Self {
            at: Timestamp::parse(at).ok_or_else(|| format!("bad timestamp {at:?}"))?,
            from: account(from_bank, from),
            to: account(to_bank, to),
            amount_received: amount(received)?,
            currency_received: currency(cur_r)
                .ok_or_else(|| format!("unknown currency {cur_r:?}"))?,
            amount_paid: amount(paid)?,
            currency_paid: currency(cur_p).ok_or_else(|| format!("unknown currency {cur_p:?}"))?,
            format: payment_format(format)
                .ok_or_else(|| format!("unknown payment format {format:?}"))?,
            laundering: match *label {
                "0" => false,
                "1" => true,
                other => return Err(format!("bad label {other:?}")),
            },
        })
    }

    pub(crate) fn key(&self) -> RowKey {
        (
            self.at,
            self.from.clone(),
            self.to.clone(),
            self.amount_received.to_bits(),
            self.currency_received,
            self.amount_paid.to_bits(),
            self.currency_paid,
            self.format,
        )
    }
}

fn amount(text: &str) -> Result<f64, String> {
    text.parse::<f64>()
        .ok()
        .filter(|a| a.is_finite())
        .ok_or_else(|| format!("bad amount {text:?}"))
}

fn open(path: &Path) -> Result<File, ExtractError> {
    File::open(path).map_err(|source| ExtractError::Io {
        path: path.to_path_buf(),
        source,
    })
}

/// The whole text of a file.
pub(crate) fn read_text(path: &Path) -> Result<String, ExtractError> {
    std::fs::read_to_string(path).map_err(|source| ExtractError::Io {
        path: path.to_path_buf(),
        source,
    })
}

fn bad_row(path: &Path, line: u64, reason: impl Into<String>) -> ExtractError {
    ExtractError::BadRow {
        file: path.to_path_buf(),
        line,
        reason: reason.into(),
    }
}

/// Calls `f` with each data row of a CSV file (header skipped), its row number from 0, its
/// line number and its fields.
fn for_each_csv_row(
    path: &Path,
    mut f: impl FnMut(u64, u64, &[&str]) -> Result<(), ExtractError>,
) -> Result<(), ExtractError> {
    let mut reader = csv::ReaderBuilder::new()
        .flexible(true)
        .from_reader(open(path)?);
    let mut record = csv::StringRecord::new();
    let mut row = 0;
    loop {
        match reader.read_record(&mut record) {
            Ok(false) => return Ok(()),
            Ok(true) => {}
            Err(e) => {
                let line = e
                    .position()
                    .map_or(reader.position().line(), csv::Position::line);
                return Err(bad_row(path, line, e.to_string()));
            }
        }
        let fields: Vec<&str> = record.iter().collect();
        let line = record
            .position()
            .expect("a record read has a position")
            .line();
        f(row, line, &fields)?;
        row += 1;
    }
}

/// Calls `f` with each row of the transactions file and its row number from 0.
pub(crate) fn for_each_txn(path: &Path, mut f: impl FnMut(u64, Row)) -> Result<(), ExtractError> {
    for_each_csv_row(path, |row, line, fields| {
        f(row, Row::parse(fields).map_err(|e| bad_row(path, line, e))?);
        Ok(())
    })
}

/// One row of the accounts file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AccountRow {
    pub(crate) bank_name: String,
    pub(crate) account: DatasetAccount,
    pub(crate) entity: String,
}

pub(crate) fn read_accounts(path: &Path) -> Result<Vec<AccountRow>, ExtractError> {
    let mut rows = Vec::new();
    for_each_csv_row(path, |_, line, fields| {
        let [bank_name, bank, account, entity, _entity_name] = fields else {
            return Err(bad_row(
                path,
                line,
                format!("expected 5 columns, found {}", fields.len()),
            ));
        };
        rows.push(AccountRow {
            bank_name: (*bank_name).to_string(),
            account: DatasetAccount {
                bank: normalize_bank(bank),
                account: (*account).to_string(),
            },
            entity: (*entity).to_string(),
        });
        Ok(())
    })?;
    Ok(rows)
}

/// One `BEGIN LAUNDERING ATTEMPT` block of the patterns file.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Pattern {
    pub(crate) typology: Typology,
    /// Each transaction line with its line number in the file, from 1.
    pub(crate) lines: Vec<(u64, Row)>,
}

const BEGIN: &str = "BEGIN LAUNDERING ATTEMPT - ";
const END: &str = "END LAUNDERING ATTEMPT";

/// Every pattern in the file, in order: pattern *n* is the *n*th `BEGIN` line, from 0.
pub(crate) fn read_patterns(path: &Path) -> Result<Vec<Pattern>, ExtractError> {
    let text = read_text(path)?;
    let mut patterns: Vec<Pattern> = Vec::new();
    for (n, line) in (1..).zip(text.lines()) {
        let line = line.trim();
        if let Some(header) = line.strip_prefix(BEGIN) {
            let name = header.split(':').next().unwrap_or_default().trim();
            let typology = typology(name)
                .ok_or_else(|| bad_row(path, n, format!("unknown typology {name:?}")))?;
            patterns.push(Pattern {
                typology,
                lines: Vec::new(),
            });
        } else if !line.is_empty() && !line.starts_with(END) {
            let fields: Vec<&str> = line.split(',').collect();
            let row = Row::parse(&fields).map_err(|e| bad_row(path, n, e))?;
            let pattern = patterns
                .last_mut()
                .ok_or_else(|| bad_row(path, n, "transaction line before any BEGIN line"))?;
            pattern.lines.push((n, row));
        }
    }
    Ok(patterns)
}
