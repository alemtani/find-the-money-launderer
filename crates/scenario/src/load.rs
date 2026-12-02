//! Loading a scenario file and refusing one that is structurally broken.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::Path;

use serde::Deserialize;

use thiserror::Error;

use crate::model::{
    Account, AccountId, BankId, ClientId, Currency, Day, Holder, Minute, Scenario, TxnId,
};

/// Every format version this loader can read. Old versions stay readable: games are pinned to
/// the scenario version they started on.
pub const SUPPORTED_FORMAT_VERSIONS: &[u32] = &[1];

#[derive(Debug, Error, PartialEq)]
pub enum LoadError {
    #[error("can't read {path}: {message}")]
    Io { path: String, message: String },
    #[error("not a valid scenario file: {0}")]
    Parse(String),
    #[error("format version {0} isn't supported (supported: {SUPPORTED_FORMAT_VERSIONS:?})")]
    UnsupportedFormat(u32),
    #[error("the scenario is inconsistent: {0:?}")]
    Invalid(Vec<Problem>),
}

/// One structural problem in a scenario file. The loader reports all of them at once.
#[derive(Debug, Clone, PartialEq)]
pub enum Problem {
    DuplicateBank(BankId),
    DuplicateAccount(AccountId),
    DuplicateClient(ClientId),
    DuplicateTxn(TxnId),
    UnknownBank {
        referenced_by: String,
        bank: BankId,
    },
    UnknownAccount {
        referenced_by: String,
        account: AccountId,
    },
    UnknownClient {
        referenced_by: String,
        client: ClientId,
    },
    UnknownTxn {
        referenced_by: String,
        txn: TxnId,
    },
    ClientWithoutAccount(ClientId),
    DayOutOfRange {
        referenced_by: String,
        day: Day,
    },
    MinuteOutOfRange {
        referenced_by: String,
        minute: Minute,
    },
    NegativeAmount {
        referenced_by: String,
    },
    BadOpenDate {
        account: AccountId,
        date: String,
    },
    MissingUsdRate(Currency),
    BadUsdRate(Currency),
    NoSarOnDay0,
    NoSars,
    NoWinningSarDay {
        first_sar_day: Day,
        cash_out_day: Day,
    },
    CashOutNotLaundering(TxnId),
    CashOutNotOnDayK {
        txn: TxnId,
        day: Day,
        cash_out_day: Day,
    },
    CashOutNotLaunderers(TxnId),
    CashOutNotLast {
        cash_out: TxnId,
        later: TxnId,
    },
    LaundererIsDecoy(ClientId),
    DuplicateDecoy(ClientId),
}

/// Parse and validate a scenario file's contents.
pub fn from_json(json: &str) -> Result<Scenario, LoadError> {
    // Read the format version alone first: another version may have different fields.
    #[derive(Deserialize)]
    struct Probe {
        format_version: u32,
    }
    let parse = |e: serde_json::Error| LoadError::Parse(e.to_string());
    let probe: Probe = serde_json::from_str(json).map_err(parse)?;
    if !SUPPORTED_FORMAT_VERSIONS.contains(&probe.format_version) {
        return Err(LoadError::UnsupportedFormat(probe.format_version));
    }
    // Only format 1 exists. A later format adds an upgrade from 1 here.
    let scenario: Scenario = serde_json::from_str(json).map_err(parse)?;
    let problems = validate(&scenario);
    if problems.is_empty() {
        Ok(scenario)
    } else {
        Err(LoadError::Invalid(problems))
    }
}

/// Read, parse and validate a scenario file.
pub fn load_file(path: &Path) -> Result<Scenario, LoadError> {
    let json = std::fs::read_to_string(path).map_err(|e| LoadError::Io {
        path: path.display().to_string(),
        message: e.to_string(),
    })?;
    from_json(&json)
}

/// Every structural problem in `s`. Content checks (six clients, visibility, baselines) are
/// scenario lint, not loading.
fn validate(s: &Scenario) -> Vec<Problem> {
    let mut p = Vec::new();
    let k = s.answer.cash_out_day;

    // IDs are unique. Hidden accounts share the account namespace.
    let all_accounts: Vec<&Account> = s.accounts.iter().chain(&s.answer.hidden_accounts).collect();
    for id in duplicates(s.banks.iter().map(|b| &b.id)) {
        p.push(Problem::DuplicateBank(id.clone()));
    }
    for id in duplicates(all_accounts.iter().map(|a| &a.id)) {
        p.push(Problem::DuplicateAccount(id.clone()));
    }
    for id in duplicates(s.clients.iter().map(|c| &c.id)) {
        p.push(Problem::DuplicateClient(id.clone()));
    }
    for id in duplicates(s.transactions.iter().map(|t| &t.id)) {
        p.push(Problem::DuplicateTxn(id.clone()));
    }

    let banks: HashSet<&BankId> = s.banks.iter().map(|b| &b.id).collect();
    let clients: HashSet<&ClientId> = s.clients.iter().map(|c| &c.id).collect();
    let public: HashSet<&AccountId> = s.accounts.iter().map(|a| &a.id).collect();
    let any_account: HashSet<&AccountId> = all_accounts.iter().map(|a| &a.id).collect();
    let txns: BTreeMap<&TxnId, &crate::model::Txn> =
        s.transactions.iter().map(|t| (&t.id, t)).collect();

    // Banks, clients and accounts.
    if !banks.contains(&s.case.bank) {
        p.push(Problem::UnknownBank {
            referenced_by: "case".into(),
            bank: s.case.bank.clone(),
        });
    }
    let mut clients_with_accounts = BTreeSet::new();
    for a in &all_accounts {
        let by = format!("account {}", a.id);
        if !banks.contains(&a.bank) {
            p.push(Problem::UnknownBank {
                referenced_by: by.clone(),
                bank: a.bank.clone(),
            });
        }
        if let Holder::Client { client, opened } = &a.holder {
            if !clients.contains(client) {
                p.push(Problem::UnknownClient {
                    referenced_by: by,
                    client: client.clone(),
                });
            }
            if !is_iso_date(opened) {
                p.push(Problem::BadOpenDate {
                    account: a.id.clone(),
                    date: opened.clone(),
                });
            }
            clients_with_accounts.insert(client);
        }
    }
    for c in &s.clients {
        if !clients_with_accounts.contains(&c.id) {
            p.push(Problem::ClientWithoutAccount(c.id.clone()));
        }
    }

    // Transactions and hidden hops.
    let mut currencies = BTreeSet::new();
    let check_when = |p: &mut Vec<Problem>, by: &str, day: Day, minute: Minute| {
        if !(1..=k).contains(&day) {
            p.push(Problem::DayOutOfRange {
                referenced_by: by.into(),
                day,
            });
        }
        if minute >= 24 * 60 {
            p.push(Problem::MinuteOutOfRange {
                referenced_by: by.into(),
                minute,
            });
        }
    };
    for t in &s.transactions {
        let by = format!("transaction {}", t.id);
        check_when(&mut p, &by, t.day, t.minute);
        for account in [&t.from, &t.to] {
            if !public.contains(account) {
                p.push(Problem::UnknownAccount {
                    referenced_by: by.clone(),
                    account: account.clone(),
                });
            }
        }
        if t.amount_paid < 0.0 || t.amount_received < 0.0 {
            p.push(Problem::NegativeAmount { referenced_by: by });
        }
        currencies.insert(t.currency_paid);
        currencies.insert(t.currency_received);
    }
    for (i, h) in s.answer.hidden_hops.iter().enumerate() {
        let by = format!("hidden hop {}", i + 1);
        check_when(&mut p, &by, h.day, h.minute);
        for account in [&h.from, &h.to] {
            if !any_account.contains(account) {
                p.push(Problem::UnknownAccount {
                    referenced_by: by.clone(),
                    account: account.clone(),
                });
            }
        }
        if h.amount_paid < 0.0 {
            p.push(Problem::NegativeAmount { referenced_by: by });
        }
        currencies.insert(h.currency_paid);
    }
    for step in &s.answer.walkthrough {
        if !(1..=k).contains(&step.day) {
            p.push(Problem::DayOutOfRange {
                referenced_by: "walkthrough".into(),
                day: step.day,
            });
        }
    }

    // USD rates.
    for c in currencies {
        match s.usd_rates.get(&c) {
            None => p.push(Problem::MissingUsdRate(c)),
            Some(rate) if *rate <= 0.0 => p.push(Problem::BadUsdRate(c)),
            Some(_) => {}
        }
    }

    // Rules: at least one SAR, and at least one winning SAR day (first_sar_day to k − 1).
    if s.rules.first_sar_day == 0 {
        p.push(Problem::NoSarOnDay0);
    }
    if s.rules.max_sars == 0 {
        p.push(Problem::NoSars);
    }
    if s.rules.first_sar_day >= k {
        p.push(Problem::NoWinningSarDay {
            first_sar_day: s.rules.first_sar_day,
            cash_out_day: k,
        });
    }

    // The launderer, labels and decoys.
    let launderer = &s.answer.launderer;
    if !clients.contains(launderer) {
        p.push(Problem::UnknownClient {
            referenced_by: "launderer".into(),
            client: launderer.clone(),
        });
    }
    for id in &s.answer.laundering_txns {
        if !txns.contains_key(id) {
            p.push(Problem::UnknownTxn {
                referenced_by: "laundering_txns".into(),
                txn: id.clone(),
            });
        }
    }
    let mut decoys = BTreeSet::new();
    for d in &s.answer.decoys {
        if !clients.contains(&d.client) {
            p.push(Problem::UnknownClient {
                referenced_by: "decoy".into(),
                client: d.client.clone(),
            });
        }
        if &d.client == launderer {
            p.push(Problem::LaundererIsDecoy(d.client.clone()));
        }
        if !decoys.insert(&d.client) {
            p.push(Problem::DuplicateDecoy(d.client.clone()));
        }
    }

    // The cash-out: the launderer's last laundering transaction, on day k.
    let cash_out_id = &s.answer.cash_out_txn;
    match txns.get(cash_out_id) {
        None => p.push(Problem::UnknownTxn {
            referenced_by: "cash_out_txn".into(),
            txn: cash_out_id.clone(),
        }),
        Some(cash_out) => {
            if !s.answer.laundering_txns.contains(cash_out_id) {
                p.push(Problem::CashOutNotLaundering(cash_out_id.clone()));
            }
            if cash_out.day != k {
                p.push(Problem::CashOutNotOnDayK {
                    txn: cash_out_id.clone(),
                    day: cash_out.day,
                    cash_out_day: k,
                });
            }
            let launderers_account = |id: &AccountId| {
                s.account(id).is_some_and(
                    |a| matches!(&a.holder, Holder::Client { client, .. } if client == launderer),
                )
            };
            if !(launderers_account(&cash_out.from) || launderers_account(&cash_out.to)) {
                p.push(Problem::CashOutNotLaunderers(cash_out_id.clone()));
            }
            let when = |t: &crate::model::Txn| (t.day, t.minute);
            for id in &s.answer.laundering_txns {
                if let Some(t) = txns.get(id)
                    && when(t) > when(cash_out)
                {
                    p.push(Problem::CashOutNotLast {
                        cash_out: cash_out_id.clone(),
                        later: id.clone(),
                    });
                }
            }
        }
    }

    p
}

/// IDs that appear more than once, each reported once.
fn duplicates<'a, T: Ord + 'a>(ids: impl Iterator<Item = &'a T>) -> BTreeSet<&'a T> {
    let mut seen = BTreeSet::new();
    ids.filter(|id| !seen.insert(*id)).collect()
}

/// `YYYY-MM-DD` with a month from 1 to 12 and a day from 1 to 31.
fn is_iso_date(s: &str) -> bool {
    let b = s.as_bytes();
    let digits = |r: std::ops::Range<usize>| b[r.clone()].iter().all(u8::is_ascii_digit);
    if b.len() != 10
        || b[4] != b'-'
        || b[7] != b'-'
        || !digits(0..4)
        || !digits(5..7)
        || !digits(8..10)
    {
        return false;
    }
    let month: u8 = s[5..7].parse().unwrap_or(0);
    let day: u8 = s[8..10].parse().unwrap_or(0);
    (1..=12).contains(&month) && (1..=31).contains(&day)
}
