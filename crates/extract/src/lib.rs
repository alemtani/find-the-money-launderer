//! Scenario extraction from the AMLworld HI-Small dataset (DESIGN.md §5.3, §6.9).
//!
//! This crate reads the dataset and a scenario's private `config.toml`, selects what the
//! scenario is built from ([`select`]), and draws its disguise from the config's seed
//! ([`disguise`]): opaque IDs keyed by the selection's dataset keys, and the time-of-day warp.
//! [`stub`] lists the counterparties and transactions that still need authored text, and
//! [`join`] puts the authored [`Content`] together with the selection and its disguise into a
//! [`scenario::Scenario`], which [`write_scenario`] writes for the server to load. A [`Selection`] still carries dataset keys (bank IDs, account IDs,
//! transaction rows, labels); only the join decides what reaches a scenario file.

mod banks;
mod config;
mod content;
mod disguise;
mod error;
pub mod hi_small;
mod read;
mod select;
mod stub;
mod write;

pub use banks::{BankNames, bank_country, home_currency};
pub use config::{Config, parse_config, read_config};
pub use content::{CaseText, Content, ContentKey, DebriefText, join, parse_content, read_content};
pub use disguise::{Disguise, TimeWarp, disguise, seeded_rng};
pub use error::ExtractError;
pub use select::{
    DataFiles, DatasetAccount, DatasetDay, MAX_CASH_OUT_DAY, RawTxn, Selection, select,
};
pub use stub::{Written, parse_written, read_written, stub};
pub use write::write_scenario;
