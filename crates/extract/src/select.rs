//! Selection: what a scenario is built from, read out of HI-Small for one config.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use scenario::{ClientId, Currency, Day, Minute, PaymentFormat, Typology, Weekday};

use crate::{Config, ExtractError};

/// The latest cash-out day a scenario may have: days 11 on are a sparse tail where most
/// transactions are laundering (DECISIONS.md, Time).
pub const MAX_CASH_OUT_DAY: Day = 10;

/// A day counted from the dataset's first day, which is day 1. Hidden hops can fall after the
/// game window, so this isn't capped like a scenario [`Day`].
pub type DatasetDay = u32;

/// The three HI-Small files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataFiles {
    pub transactions: PathBuf,
    pub accounts: PathBuf,
    pub patterns: PathBuf,
}

impl DataFiles {
    /// `HI-Small_Trans.csv`, `HI-Small_accounts.csv` and `HI-Small_Patterns.txt` in `dir`.
    pub fn in_dir(dir: &Path) -> Self {
        todo!("{}", dir.display())
    }
}

/// An account as the dataset names it: a bank ID (leading zeros removed) and an account ID.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DatasetAccount {
    pub bank: String,
    pub account: String,
}

/// One dataset transaction, with its label.
#[derive(Debug, Clone, PartialEq)]
pub struct RawTxn {
    /// The data row in `HI-Small_Trans.csv`, from 0 (the spike's `txn_id`). The dataset key
    /// that authored references are written against.
    pub row: u64,
    pub day: DatasetDay,
    /// Minutes since midnight, before the time-of-day warp (A3).
    pub minute: Minute,
    pub from: DatasetAccount,
    pub to: DatasetAccount,
    pub amount_paid: f64,
    pub currency_paid: Currency,
    pub amount_received: f64,
    pub currency_received: Currency,
    pub format: PaymentFormat,
    /// The dataset's `Is Laundering` label.
    pub laundering: bool,
}

/// What a scenario is built from, still in dataset terms.
#[derive(Debug, Clone, PartialEq)]
pub struct Selection {
    /// The pattern's typology, from its `BEGIN LAUNDERING ATTEMPT` line.
    pub typology: Typology,
    /// The weekday of the dataset's first day, which is day 1.
    pub day1_weekday: Weekday,
    /// The one client that takes part in the pattern.
    pub launderer: ClientId,
    /// Each client's accounts at the scenario's bank.
    pub client_accounts: BTreeMap<ClientId, Vec<DatasetAccount>>,
    /// Every transaction on days 1 to *k* with a client's account on either side, in row order.
    pub transactions: Vec<RawTxn>,
    /// *k*: the day of the launderer's last transaction in the pattern.
    pub cash_out_day: Day,
    /// The row of the launderer's last transaction in the pattern: the latest on day *k*, the
    /// later row on a tie.
    pub cash_out_row: u64,
    /// The pattern's transactions with no client's account on either side, in row order.
    pub hidden_hops: Vec<RawTxn>,
    /// The accounts file's name for every bank in `transactions` and `hidden_hops`; `None` for
    /// a bank the accounts file doesn't list.
    pub bank_names: BTreeMap<String, Option<String>>,
    /// USD per unit of every currency in `transactions` and `hidden_hops`, from the dataset's
    /// own cross-currency rows as in the spike.
    pub usd_rates: BTreeMap<Currency, f64>,
}

/// Reads the dataset and selects what the scenario for `config` is built from.
pub fn select(files: &DataFiles, config: &Config) -> Result<Selection, ExtractError> {
    todo!("{files:?} {config:?}")
}
