//! A scenario's authored `content.toml` and its join to the selected, disguised data
//! (DECISIONS.md, "A `stub` command lists", A4b).

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

use scenario::{
    ClientId, Decoy, LaundererText, Scenario, ScenarioId, Verdicts, WalkthroughStep,
};
use serde::Deserialize;

use crate::{BankNames, DatasetAccount, Disguise, ExtractError, Selection};

/// Everything in a scenario's file that the dataset doesn't give: text, keyed in dataset terms
/// where it belongs to a counterparty or a transaction.
///
/// ```toml
/// id = "28"
/// version = 1
/// [case]                      # title, briefing
/// [bank_names]                # ours, and [bank_names.by_country]
/// [[clients]]                 # id, name, kind, category, description, word_on_street
/// [counterparties.<bank>]     # <account> = "name"
/// [references]                # <row> = "reference"
/// [debrief]                   # typology_text, launderer_text, walkthrough, decoys, verdicts
/// ```
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Content {
    pub id: ScenarioId,
    pub version: u32,
    pub case: CaseText,
    pub bank_names: BankNames,
    pub clients: Vec<scenario::Client>,
    /// External names by dataset bank (no leading zeros), then dataset account.
    pub counterparties: BTreeMap<String, BTreeMap<String, String>>,
    /// Payment references by dataset row.
    pub references: BTreeMap<u64, String>,
    pub debrief: DebriefText,
}

/// The case list's and briefing's text.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaseText {
    pub title: String,
    pub briefing: String,
}

/// The debrief's text, all of it in the scenario's answer key.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DebriefText {
    pub typology_text: String,
    pub launderer_text: LaundererText,
    pub walkthrough: Vec<WalkthroughStep>,
    pub decoys: Vec<Decoy>,
    pub verdicts: Verdicts,
}

/// A content entry, in dataset terms, for the join's refusal.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum ContentKey {
    Client(ClientId),
    Counterparty(DatasetAccount),
    Reference(u64),
}

impl fmt::Display for ContentKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

/// Parses a `content.toml`.
pub fn parse_content(text: &str) -> Result<Content, ExtractError> {
    todo!()
}

/// Reads and parses a `content.toml`.
pub fn read_content(path: &Path) -> Result<Content, ExtractError> {
    todo!()
}

/// The scenario file for `selection`, disguised by `disguise`, with `content`'s text.
pub fn join(
    selection: &Selection,
    disguise: &Disguise,
    content: &Content,
) -> Result<Scenario, ExtractError> {
    todo!()
}
