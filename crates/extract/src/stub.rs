//! The authoring stub: every counterparty and transaction still without text (DECISIONS.md,
//! "A `stub` command lists").

use std::collections::BTreeSet;
use std::path::Path;

use crate::{DatasetAccount, ExtractError, Selection};

/// The counterparty names and transaction references a scenario's `content.toml` already gives
/// text for. Only those two tables are read; the rest of the file is the build's (A4b).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Written {
    counterparties: BTreeSet<DatasetAccount>,
    references: BTreeSet<u64>,
}

/// Reads which counterparties and transactions a `content.toml` gives text for.
pub fn parse_written(_text: &str) -> Result<Written, ExtractError> {
    Ok(Written::default())
}

/// Reads and parses a `content.toml` for [`parse_written`].
pub fn read_written(_path: &Path) -> Result<Written, ExtractError> {
    Ok(Written::default())
}

/// Every counterparty and visible transaction in `selection` with no text in `written`.
pub fn stub(_selection: &Selection, _written: &Written) -> String {
    String::new()
}
