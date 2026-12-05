//! Selection: what a scenario is built from, read out of HI-Small for one config.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use scenario::{ClientId, Currency, Day, Minute, PaymentFormat, Typology, Weekday};

use crate::hi_small::{Timestamp, normalize_bank};
use crate::read::{AccountRow, Pattern, Row, RowKey, for_each_txn, read_accounts, read_patterns};
use crate::{Config, ExtractError};

/// The latest cash-out day a scenario may have: days 11 on are a sparse tail where most
/// transactions are laundering (DECISIONS.md, Time).
pub const MAX_CASH_OUT_DAY: Day = 10;

/// A day counted from the dataset's first day, which is day 1. Rows read from the dataset can
/// fall after the game window, so this isn't capped like a scenario [`Day`].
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
        Self {
            transactions: dir.join("HI-Small_Trans.csv"),
            accounts: dir.join("HI-Small_accounts.csv"),
            patterns: dir.join("HI-Small_Patterns.txt"),
        }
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
    /// The scenario's bank, a dataset bank ID without leading zeros.
    pub bank: String,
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
    /// The pattern's transactions on days 1 to *k* with no client's account on either side, in
    /// row order. Hops after *k* are left out: the debrief's graph ends at the cash-out.
    pub hidden_hops: Vec<RawTxn>,
    /// The accounts file's name for every bank in `transactions` and `hidden_hops`.
    pub bank_names: BTreeMap<String, String>,
    /// USD per unit of every currency in `transactions` and `hidden_hops`, from the dataset's
    /// own cross-currency rows as in the spike.
    pub usd_rates: BTreeMap<Currency, f64>,
}

impl Selection {
    /// The client of each client account at the scenario's bank.
    pub(crate) fn clients_by_account(&self) -> BTreeMap<&DatasetAccount, &ClientId> {
        let accounts = self.client_accounts.iter();
        accounts
            .flat_map(|(client, accounts)| accounts.iter().map(move |a| (a, client)))
            .collect()
    }
}

/// Reads the dataset and selects what the scenario for `config` is built from.
pub fn select(files: &DataFiles, config: &Config) -> Result<Selection, ExtractError> {
    let cast = Cast::new(config, &read_accounts(&files.accounts)?)?;
    let pattern = read_patterns(&files.patterns)?
        .into_iter()
        .nth(usize::try_from(config.pattern).unwrap_or(usize::MAX))
        .ok_or(ExtractError::PatternNotFound(config.pattern))?;
    let scan = Scan::run(&files.transactions, &cast, &pattern)?;
    let launderer = scan.launderer(&cast, config.pattern)?;
    if let Some(innocent) = scan.labelled.iter().find(|c| **c != launderer) {
        return Err(ExtractError::InnocentHasLaundering(innocent.clone()));
    }
    let first = scan.first.expect("a pattern row was read");
    let raw = |(row, r): &(u64, Row)| RawTxn::new(*row, r, &first);
    // Every pattern row with a client is the launderer's: `launderer` checked there is one.
    let (mut hidden_hops, launderers): (Vec<RawTxn>, Vec<RawTxn>) = scan
        .pattern_rows
        .iter()
        .map(raw)
        .partition(|t| cast.clients_on(&t.from, &t.to).next().is_none());
    let (cash_out_day, cash_out_row) = cash_out(&launderers)?;
    let in_play = |t: &RawTxn| t.day <= DatasetDay::from(cash_out_day);
    hidden_hops.retain(in_play);
    let transactions: Vec<RawTxn> = scan.client_rows.iter().map(raw).filter(in_play).collect();
    let selected = || transactions.iter().chain(&hidden_hops);
    Ok(Selection {
        typology: pattern.typology,
        day1_weekday: first.weekday(),
        launderer,
        cash_out_day,
        cash_out_row,
        bank_names: cast.bank_names(selected())?,
        bank: cast.bank.clone(),
        usd_rates: usd_rates(&scan.ratios, selected())?,
        client_accounts: cast.at_bank_by_client(),
        transactions,
        hidden_hops,
    })
}

/// *k* and the cash-out row: the day of the launderer's last pattern transaction, and the
/// latest transaction that day (the later row on a tie).
fn cash_out(launderers: &[RawTxn]) -> Result<(Day, u64), ExtractError> {
    let last = launderers
        .iter()
        .max_by_key(|t| (t.day, t.minute, t.row))
        .expect("the launderer is in the pattern");
    let k = Day::try_from(last.day)
        .ok()
        .filter(|k| *k <= MAX_CASH_OUT_DAY)
        .ok_or(ExtractError::CashOutTooLate(last.day))?;
    Ok((k, last.row))
}

impl RawTxn {
    fn new(row: u64, r: &Row, first: &Timestamp) -> Self {
        let day = r.at.days_since_epoch() - first.days_since_epoch() + 1;
        Self {
            row,
            day: DatasetDay::try_from(day).expect("no row is before the first date"),
            minute: r.at.minute_of_day(),
            from: r.from.clone(),
            to: r.to.clone(),
            amount_paid: r.amount_paid,
            currency_paid: r.currency_paid,
            amount_received: r.amount_received,
            currency_received: r.currency_received,
            format: r.format,
            laundering: r.laundering,
        }
    }
}

/// The six clients' accounts, and the accounts file's bank names.
struct Cast {
    /// The scenario's bank, without leading zeros.
    bank: String,
    /// Client accounts at the scenario's bank: what the bank sees.
    at_bank: BTreeMap<DatasetAccount, ClientId>,
    /// Client entities' accounts at any bank: what innocence is checked on.
    anywhere: BTreeMap<DatasetAccount, ClientId>,
    bank_names: HashMap<String, String>,
}

impl Cast {
    fn new(config: &Config, accounts: &[AccountRow]) -> Result<Self, ExtractError> {
        let bank = normalize_bank(&config.bank);
        let mut by_entity: HashMap<&str, &ClientId> = HashMap::new();
        for (client, entity) in &config.clients {
            if by_entity.insert(entity, client).is_some() {
                return Err(ExtractError::EntityTwice(entity.clone()));
            }
        }
        let mut cast = Self {
            bank: bank.clone(),
            at_bank: BTreeMap::new(),
            anywhere: BTreeMap::new(),
            bank_names: HashMap::new(),
        };
        for a in accounts {
            cast.bank_names
                .entry(a.account.bank.clone())
                .or_insert_with(|| a.bank_name.clone());
            let Some(client) = by_entity.get(a.entity.as_str()) else {
                continue;
            };
            cast.anywhere.insert(a.account.clone(), (*client).clone());
            if a.account.bank == bank {
                cast.at_bank.insert(a.account.clone(), (*client).clone());
            }
        }
        let present: BTreeSet<&ClientId> = cast.at_bank.values().collect();
        if let Some((client, entity)) = config.clients.iter().find(|(c, _)| !present.contains(c)) {
            return Err(ExtractError::NoAccountAtBank {
                client: client.clone(),
                entity: entity.clone(),
            });
        }
        Ok(cast)
    }

    /// The clients whose accounts at the bank are on either side of a transaction.
    fn clients_on<'a>(
        &'a self,
        from: &'a DatasetAccount,
        to: &'a DatasetAccount,
    ) -> impl Iterator<Item = &'a ClientId> {
        [from, to].into_iter().filter_map(|a| self.at_bank.get(a))
    }

    fn at_bank_by_client(&self) -> BTreeMap<ClientId, Vec<DatasetAccount>> {
        let mut by_client: BTreeMap<ClientId, Vec<DatasetAccount>> = BTreeMap::new();
        for (account, client) in &self.at_bank {
            by_client
                .entry(client.clone())
                .or_default()
                .push(account.clone());
        }
        by_client
    }

    /// The accounts file's name for every bank in `txns`. HI-Small lists every bank its
    /// transactions use, so one it doesn't list refuses the extraction.
    fn bank_names<'a>(
        &self,
        txns: impl Iterator<Item = &'a RawTxn>,
    ) -> Result<BTreeMap<String, String>, ExtractError> {
        txns.flat_map(|t| [&t.from.bank, &t.to.bank])
            .map(|bank| match self.bank_names.get(bank) {
                Some(name) => Ok((bank.clone(), name.clone())),
                None => Err(ExtractError::BankNotListed(bank.clone())),
            })
            .collect()
    }
}

/// What one pass over the transactions file collects.
struct Scan {
    /// The earliest timestamp in the file: its date is day 1.
    first: Option<Timestamp>,
    /// Received ÷ paid for each currency, over the rows paid in USD and received in another.
    ratios: BTreeMap<Currency, Vec<f64>>,
    /// Rows with a client's account at the bank on either side.
    client_rows: Vec<(u64, Row)>,
    /// Rows that match a line of the pattern.
    pattern_rows: Vec<(u64, Row)>,
    /// Clients with a laundering row on an account at any bank.
    labelled: BTreeSet<ClientId>,
}

impl Scan {
    fn run(path: &Path, cast: &Cast, pattern: &Pattern) -> Result<Self, ExtractError> {
        let mut lines: HashMap<RowKey, Vec<u64>> = HashMap::new();
        for (line, row) in &pattern.lines {
            lines.entry(row.key()).or_default().push(*line);
        }
        let mut matched: BTreeSet<u64> = BTreeSet::new();
        let mut scan = Self {
            first: None,
            ratios: BTreeMap::new(),
            client_rows: Vec::new(),
            pattern_rows: Vec::new(),
            labelled: BTreeSet::new(),
        };
        for_each_txn(path, |n, row| {
            scan.first = Some(scan.first.map_or(row.at, |f| f.min(row.at)));
            if row.currency_paid == Currency::USD && row.currency_received != Currency::USD {
                let ratio = row.amount_received / row.amount_paid;
                scan.ratios
                    .entry(row.currency_received)
                    .or_default()
                    .push(ratio);
            }
            if row.laundering {
                let owners = [&row.from, &row.to].map(|a| cast.anywhere.get(a));
                scan.labelled.extend(owners.into_iter().flatten().cloned());
            }
            if let Some(found) = lines.get(&row.key()) {
                matched.extend(found);
                scan.pattern_rows.push((n, row.clone()));
            }
            if cast.clients_on(&row.from, &row.to).next().is_some() {
                scan.client_rows.push((n, row));
            }
        })?;
        if let Some((line, _)) = pattern.lines.iter().find(|(l, _)| !matched.contains(l)) {
            return Err(ExtractError::PatternTxnNotFound { line: *line });
        }
        Ok(scan)
    }

    /// The one client with an account at the bank in the pattern.
    fn launderer(&self, cast: &Cast, pattern: u32) -> Result<ClientId, ExtractError> {
        let clients: BTreeSet<&ClientId> = self
            .pattern_rows
            .iter()
            .flat_map(|(_, r)| cast.clients_on(&r.from, &r.to))
            .collect();
        match clients.into_iter().collect::<Vec<_>>()[..] {
            [] => Err(ExtractError::NoLaunderer(pattern)),
            [one] => Ok(one.clone()),
            ref several => Err(ExtractError::SeveralLaunderers(
                several.iter().map(|c| (*c).clone()).collect(),
            )),
        }
    }
}

/// USD per unit of each currency the selected rows use: 1 ÷ the median ratio (the spike's
/// `usd_rates`, which takes the median of units per USD).
fn usd_rates<'a>(
    ratios: &BTreeMap<Currency, Vec<f64>>,
    txns: impl Iterator<Item = &'a RawTxn>,
) -> Result<BTreeMap<Currency, f64>, ExtractError> {
    let used: BTreeSet<Currency> = txns
        .flat_map(|t| [t.currency_paid, t.currency_received])
        .collect();
    used.into_iter()
        .map(|c| {
            if c == Currency::USD {
                return Ok((c, 1.0));
            }
            let per_usd = ratios
                .get(&c)
                .map(|r| median(r))
                .ok_or(ExtractError::NoUsdRate(c))?;
            Ok((c, 1.0 / per_usd))
        })
        .collect()
}

/// The median of a non-empty list: the mean of the middle two for an even count, as pandas.
fn median(values: &[f64]) -> f64 {
    let mut v = values.to_vec();
    v.sort_by(f64::total_cmp);
    let mid = v.len() / 2;
    if v.len().is_multiple_of(2) {
        (v[mid - 1] + v[mid]) / 2.0
    } else {
        v[mid]
    }
}
