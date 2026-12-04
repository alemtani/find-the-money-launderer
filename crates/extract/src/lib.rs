//! Scenario extraction from the AMLworld HI-Small dataset (DESIGN.md §5.3, §6.9).
//!
//! This crate reads the dataset and a scenario's private `config.toml`, and selects what the
//! scenario is built from. Everything it returns still carries dataset keys (bank IDs, account
//! IDs, transaction rows, labels): disguise (A3) and the content join and file output (A4) come
//! after it, and only they decide what reaches a scenario file.

mod config;
mod disguise;
mod error;
pub mod hi_small;
mod read;
mod select;

pub use config::{Config, parse_config, read_config};
pub use disguise::{Disguise, TimeWarp, disguise, seeded_rng};
pub use error::ExtractError;
pub use select::{
    DataFiles, DatasetAccount, DatasetDay, MAX_CASH_OUT_DAY, RawTxn, Selection, select,
};
