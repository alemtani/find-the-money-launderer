//! A scenario's extractor config, `config.toml` in the private admin repository (DESIGN.md §6.9).

use std::collections::BTreeMap;
use std::path::Path;

use scenario::ClientId;
use serde::Deserialize;

use crate::ExtractError;

/// The dataset picks for one scenario and its disguise seed.
///
/// ```toml
/// pattern = 28          # the pattern's position in HI-Small_Patterns.txt, from 0
/// bank = "211"          # the player's bank, as a dataset bank ID
/// seed = 1234           # the disguise seed (A3)
///
/// [clients]             # each client's letter and dataset entity ID
/// A = "..."
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// The pattern's position in `HI-Small_Patterns.txt`, counting `BEGIN` lines from 0, as
    /// the spike numbered them.
    pub pattern: u32,
    /// The player's bank, a dataset bank ID. Leading zeros don't matter.
    pub bank: String,
    /// The disguise seed (DESIGN.md §5.3), used from A3 on.
    pub seed: u64,
    /// Each client's letter and its dataset entity ID.
    pub clients: BTreeMap<ClientId, String>,
}

/// Parses a `config.toml`.
pub fn parse_config(text: &str) -> Result<Config, ExtractError> {
    toml::from_str(text).map_err(|e| ExtractError::Config(e.to_string()))
}

/// Reads and parses a `config.toml`.
pub fn read_config(path: &Path) -> Result<Config, ExtractError> {
    let text = std::fs::read_to_string(path).map_err(|source| ExtractError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    parse_config(&text)
}
