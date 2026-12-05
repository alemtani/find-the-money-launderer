//! The authoring stub: every counterparty and transaction still without text (DECISIONS.md,
//! "A `stub` command lists").

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use scenario::ClientId;
use serde::Deserialize;

use crate::{DatasetAccount, ExtractError, RawTxn, Selection};

/// The counterparty names and transaction references a scenario's `content.toml` already gives
/// text for. Only those two tables are read; the rest of the file is the build's (A4b).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Written {
    counterparties: BTreeSet<DatasetAccount>,
    references: BTreeSet<u64>,
}

/// The two tables of `content.toml` the stub reads: names by dataset bank and account, and
/// references by transaction row.
#[derive(Deserialize)]
struct WrittenFile {
    #[serde(default)]
    counterparties: BTreeMap<String, BTreeMap<String, String>>,
    #[serde(default)]
    references: BTreeMap<String, String>,
}

/// Reads which counterparties and transactions a `content.toml` gives text for. Blank text
/// counts as none, so the stub's own empty entries are listed again. Keys that match nothing
/// are left for the build to refuse.
pub fn parse_written(text: &str) -> Result<Written, ExtractError> {
    let file: WrittenFile =
        toml::from_str(text).map_err(|e| ExtractError::Content(e.to_string()))?;
    let has_text = |text: &String| !text.trim().is_empty();
    let counterparties = file
        .counterparties
        .into_iter()
        .flat_map(|(bank, accounts)| {
            accounts
                .into_iter()
                .filter(|(_, name)| has_text(name))
                .map(move |(account, _)| DatasetAccount {
                    bank: bank.clone(),
                    account,
                })
        })
        .collect();
    let references = file
        .references
        .into_iter()
        .filter(|(_, reference)| has_text(reference))
        .filter_map(|(row, _)| row.parse().ok())
        .collect();
    Ok(Written {
        counterparties,
        references,
    })
}

/// Reads and parses a `content.toml` for [`parse_written`].
pub fn read_written(path: &Path) -> Result<Written, ExtractError> {
    let text = std::fs::read_to_string(path).map_err(|source| ExtractError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    parse_written(&text)
}

/// Every counterparty and visible transaction in `selection` with no text in `written`, as
/// TOML to merge into `content.toml`: an empty entry for each, after comment lines with every
/// row it's in. A counterparty is any account in a visible row or hidden hop that isn't a
/// client's at the scenario's bank; hidden hops get no reference.
pub fn stub(selection: &Selection, written: &Written) -> String {
    let labels = Labels::new(selection);
    let counterparties = missing_counterparties(selection, written, &labels);
    let references: Vec<&RawTxn> = selection
        .transactions
        .iter()
        .filter(|t| !written.references.contains(&t.row))
        .collect();
    if counterparties.is_empty() && references.is_empty() {
        return "# Every counterparty and transaction has text.\n".into();
    }
    let mut out =
        String::from("# Still without text: merge into content.toml and fill in each \"\".\n");
    let mut bank = None;
    for (a, lines) in counterparties {
        if bank != Some(&a.bank) {
            let name = &selection.bank_names[&a.bank];
            let _ = write!(out, "\n[counterparties.{}]  # {name}\n", a.bank);
            bank = Some(&a.bank);
        }
        let _ = writeln!(out, "{lines}{} = \"\"", a.account);
    }
    if !references.is_empty() {
        out.push_str("\n[references]\n");
    }
    for t in references {
        let _ = writeln!(out, "{}{} = \"\"", labels.describe(t, false), t.row);
    }
    out
}

/// Each counterparty with no name in `written`, with a comment line for every row it's in,
/// visible or hidden, in row order.
fn missing_counterparties<'a>(
    selection: &'a Selection,
    written: &Written,
    labels: &Labels,
) -> BTreeMap<&'a DatasetAccount, String> {
    let visible = selection.transactions.iter().map(|t| (t, false));
    let mut rows: Vec<(&RawTxn, bool)> = visible
        .chain(selection.hidden_hops.iter().map(|t| (t, true)))
        .collect();
    rows.sort_by_key(|(t, _)| t.row);
    let mut missing: BTreeMap<&DatasetAccount, String> = BTreeMap::new();
    for (t, hidden) in rows {
        for a in BTreeSet::from([&t.from, &t.to]) {
            if labels.client(a).is_none() && !written.counterparties.contains(a) {
                missing
                    .entry(a)
                    .or_default()
                    .push_str(&labels.describe(t, hidden));
            }
        }
    }
    missing
}

/// How the stub names an account: a client's at the bank by its letter, any other by
/// bank/account.
struct Labels<'a>(BTreeMap<&'a DatasetAccount, &'a ClientId>);

impl<'a> Labels<'a> {
    fn new(selection: &'a Selection) -> Self {
        let accounts = selection.client_accounts.iter();
        Self(
            accounts
                .flat_map(|(client, accounts)| accounts.iter().map(move |a| (a, client)))
                .collect(),
        )
    }

    fn client(&self, a: &DatasetAccount) -> Option<&ClientId> {
        self.0.get(a).copied()
    }

    fn label(&self, a: &DatasetAccount) -> String {
        match self.client(a) {
            Some(client) => client.to_string(),
            None => format!("{}/{}", a.bank, a.account),
        }
    }

    /// One comment line saying what a transaction does.
    fn describe(&self, t: &RawTxn, hidden: bool) -> String {
        let mut amount = format!("{:.2} {:?}", t.amount_paid, t.currency_paid);
        if (t.amount_received, t.currency_received) != (t.amount_paid, t.currency_paid) {
            let _ = write!(
                amount,
                " → {:.2} {:?}",
                t.amount_received, t.currency_received
            );
        }
        format!(
            "# row {}, day {} {:02}:{:02}: {} → {}, {amount}, {:?}{}\n",
            t.row,
            t.day,
            t.minute / 60,
            t.minute % 60,
            self.label(&t.from),
            self.label(&t.to),
            t.format,
            if hidden { " (hidden hop)" } else { "" },
        )
    }
}
