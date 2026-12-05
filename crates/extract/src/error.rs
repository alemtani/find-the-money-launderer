use std::path::PathBuf;

use scenario::{ClientId, Currency};

use crate::ContentKey;

/// Why a config or the dataset can't give a scenario. Each variant names what to fix.
#[derive(Debug, thiserror::Error)]
pub enum ExtractError {
    #[error("{path}: {source}")]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("config: {0}")]
    Config(String),
    #[error("content: {0}")]
    Content(String),
    #[error("{file} line {line}: {reason}")]
    BadRow {
        file: PathBuf,
        line: u64,
        reason: String,
    },
    #[error("config: entity {0} is given for two clients")]
    EntityTwice(String),
    #[error("client {client}: entity {entity} has no account at the scenario's bank")]
    NoAccountAtBank { client: ClientId, entity: String },
    #[error("the patterns file has no pattern {0}")]
    PatternNotFound(u32),
    #[error("patterns file line {line}: no transaction matches it")]
    PatternTxnNotFound { line: u64 },
    #[error("no client takes part in pattern {0}")]
    NoLaunderer(u32),
    #[error("several clients take part in the pattern: {0:?}")]
    SeveralLaunderers(Vec<ClientId>),
    #[error("client {0} is meant to be innocent but has a laundering transaction")]
    InnocentHasLaundering(ClientId),
    #[error("the cash-out is on dataset day {0}, after day {max}", max = crate::MAX_CASH_OUT_DAY)]
    CashOutTooLate(u32),
    #[error("no USD rate can be worked out for {0:?}")]
    NoUsdRate(Currency),
    #[error("bank {0} is in a selected transaction but not in the accounts file")]
    BankNotListed(String),
    #[error("bank {0:?}: no known country has that name")]
    UnknownBankCountry(String),
    #[error("bank names: {country} has {banks} banks to name but {names} names")]
    TooFewBankNames {
        country: String,
        banks: usize,
        names: usize,
    },
    #[error("bank names: {0:?} is given twice")]
    BankNameTwice(String),
    /// A client, counterparty or visible transaction with no content entry, or an entry that
    /// matches none, all listed in key order.
    #[error("content: {}", mismatch(missing, unmatched))]
    ContentMismatch {
        missing: Vec<ContentKey>,
        unmatched: Vec<ContentKey>,
    },
    /// Every problem lint finds in the joined scenario.
    #[error("lint: {}", problems(.0))]
    Lint(Vec<scenario::Problem>),
    #[error("scenario id {0:?} can't be a folder name: use letters, digits, - and _")]
    BadScenarioId(String),
    #[error("{0} already exists: a version is never overwritten")]
    VersionExists(PathBuf),
}

fn problems(list: &[scenario::Problem]) -> String {
    let list: Vec<String> = list.iter().map(ToString::to_string).collect();
    list.join("; ")
}

/// What a [`ExtractError::ContentMismatch`] lists, each part only when it has entries.
fn mismatch(missing: &[ContentKey], unmatched: &[ContentKey]) -> String {
    let list = |keys: &[ContentKey]| {
        let keys: Vec<String> = keys.iter().map(ToString::to_string).collect();
        keys.join(", ")
    };
    let mut parts = Vec::new();
    if !missing.is_empty() {
        parts.push(format!("no entry for {}", list(missing)));
    }
    if !unmatched.is_empty() {
        parts.push(format!("entries that match nothing: {}", list(unmatched)));
    }
    parts.join("; ")
}
