//! Scenario lint: the checks a scenario file must pass before it can be deployed.
//!
//! The admin repository's CI runs these on every scenario file (DESIGN.md §6.9), so the server
//! only ever loads files that passed. Structural checks are here now; the content checks from
//! PRD §6 (six clients, visibility, baselines, no dataset IDs) join them in M1.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use crate::model::{
    Account, AccountId, BankId, ClientId, Currency, Day, Holder, Minute, Scenario, Txn, TxnId,
};

/// One structural problem in a scenario file. [`lint`] reports all of them at once.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum Problem {
    #[error("bank ID {0} is used twice")]
    DuplicateBank(BankId),
    #[error("account ID {0} is used twice")]
    DuplicateAccount(AccountId),
    #[error("client ID {0} is used twice")]
    DuplicateClient(ClientId),
    #[error("transaction ID {0} is used twice")]
    DuplicateTxn(TxnId),
    #[error("{referenced_by} names unknown bank {bank}")]
    UnknownBank { referenced_by: String, bank: BankId },
    #[error("{referenced_by} names unknown account {account}")]
    UnknownAccount {
        referenced_by: String,
        account: AccountId,
    },
    #[error("{referenced_by} names unknown client {client}")]
    UnknownClient {
        referenced_by: String,
        client: ClientId,
    },
    #[error("{referenced_by} names unknown transaction {txn}")]
    UnknownTxn { referenced_by: String, txn: TxnId },
    #[error("client {0} has no account")]
    ClientWithoutAccount(ClientId),
    #[error("{referenced_by} is on day {day}, outside 1 to the cash-out day")]
    DayOutOfRange { referenced_by: String, day: Day },
    #[error("{referenced_by} is at minute {minute}, outside the day (0 to 1439)")]
    MinuteOutOfRange {
        referenced_by: String,
        minute: Minute,
    },
    #[error("{referenced_by} has a negative amount")]
    NegativeAmount { referenced_by: String },
    #[error("account {account} has open date {date:?}, not YYYY-MM-DD")]
    BadOpenDate { account: AccountId, date: String },
    #[error("no USD rate for {0:?}, which is used")]
    MissingUsdRate(Currency),
    #[error("the USD rate for {0:?} isn't positive")]
    BadUsdRate(Currency),
    #[error("first_sar_day is 0; days start at 1")]
    NoSarOnDay0,
    #[error("max_sars is 0")]
    NoSars,
    #[error(
        "no winning SAR day: first_sar_day {first_sar_day} is not before the cash-out day {cash_out_day}"
    )]
    NoWinningSarDay {
        first_sar_day: Day,
        cash_out_day: Day,
    },
    #[error("cash-out transaction {0} isn't labelled laundering")]
    CashOutNotLaundering(TxnId),
    #[error("cash-out transaction {txn} is on day {day}, not the cash-out day {cash_out_day}")]
    CashOutNotOnDayK {
        txn: TxnId,
        day: Day,
        cash_out_day: Day,
    },
    #[error("cash-out transaction {0} doesn't touch the launderer's accounts")]
    CashOutNotLaunderers(TxnId),
    #[error(
        "cash-out transaction {cash_out} isn't the last laundering transaction: {later} is later"
    )]
    CashOutNotLast { cash_out: TxnId, later: TxnId },
    #[error("the launderer, {0}, is also listed as a decoy")]
    LaundererIsDecoy(ClientId),
    #[error("decoy {0} is listed twice")]
    DuplicateDecoy(ClientId),
}

/// Every problem in `s`. Empty means the file can be deployed.
pub fn lint(s: &Scenario) -> Vec<Problem> {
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
    let txns: BTreeMap<&TxnId, &Txn> = s.transactions.iter().map(|t| (&t.id, t)).collect();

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
            let when = |t: &Txn| (t.day, t.minute);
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
