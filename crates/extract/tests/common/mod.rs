//! Helpers shared by the extract tests: the synthetic dataset in `tests/data` (EXPECTED.md).

#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use std::collections::BTreeMap;

use extract::{
    BankNames, Content, DataFiles, Disguise, ExtractError, Selection, disguise, parse_config,
    parse_content, select,
};

pub fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data")
}

pub fn config_path() -> PathBuf {
    data_dir().join("config.toml")
}

pub fn content_path() -> PathBuf {
    data_dir().join("content.toml")
}

/// The hand-written `content.toml` for the synthetic dataset (EXPECTED.md, "Join").
pub fn content() -> Content {
    parse_content(&std::fs::read_to_string(content_path()).unwrap()).unwrap()
}

pub fn config_text() -> String {
    std::fs::read_to_string(config_path()).unwrap()
}

/// A fresh empty directory under the system temp dir.
pub fn temp_dir(name: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("extract-{}-{name}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A copy of the synthetic dataset with `edit` applied to the text of `file`.
pub fn edited_data(file: &str, edit: impl FnOnce(String) -> String) -> PathBuf {
    let dir = temp_dir(file);
    for name in [
        "HI-Small_Trans.csv",
        "HI-Small_accounts.csv",
        "HI-Small_Patterns.txt",
    ] {
        std::fs::copy(data_dir().join(name), dir.join(name)).unwrap();
    }
    let text = std::fs::read_to_string(dir.join(file)).unwrap();
    std::fs::write(dir.join(file), edit(text)).unwrap();
    dir
}

/// Replaces exactly one occurrence of `from` in `text`.
pub fn replace_once(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "{from:?} must occur once");
    text.replacen(from, to, 1)
}

/// Selects from the dataset in `dir` with the given config text.
pub fn select_in(dir: &Path, config_text: &str) -> Result<Selection, ExtractError> {
    select(&DataFiles::in_dir(dir), &parse_config(config_text).unwrap())
}

/// Made-up bank-name content with one name per country (EXPECTED.md, "Bank names and account
/// numbers").
pub fn bank_names() -> BankNames {
    let list = |country: &str, name: &str| (country.to_string(), vec![name.to_string()]);
    BankNames {
        ours: "Ashgrove Bank".into(),
        by_country: BTreeMap::from([
            list("United Kingdom", "Kestrel Bank"),
            list("Germany", "Rheinwald Bank"),
            list("Japan", "Sakuragi Bank"),
            list("United States", "Prairie Savings"),
            list("Crypto", "Coinvault"),
        ]),
    }
}

/// `disguise` with [`bank_names`], for a selection whose banks it names.
pub fn disguised(selection: &Selection, seed: u64) -> Disguise {
    disguise(selection, seed, &bank_names()).unwrap()
}

/// The synthetic scenario: the selection, its disguise (seed 42) and `content.toml` joined.
pub fn joined_scenario() -> scenario::Scenario {
    let selection = select_in(&data_dir(), &config_text()).unwrap();
    let content = content();
    let disguise = disguise(&selection, 42, &content.bank_names).unwrap();
    extract::join(&selection, &disguise, &content).unwrap()
}
