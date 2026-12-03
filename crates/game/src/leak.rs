//! The leak scanner: finds hidden information in a response's JSON (DESIGN.md §6.5, the leak
//! markers in the fixture's `EXPECTED.md`).
//!
//! It reads the JSON text, not a typed view, so the same scanner checks views built in this
//! crate and raw HTTP bodies from the server. What it looks for depends only on the scenario,
//! so [`LeakScanner::new`] works it out once and [`LeakScanner::scan`] only searches.

use scenario::{AccountId, Day, Scenario, TxnId};

use crate::{Game, Outcome};

/// When a response was made: what it may show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Moment {
    Playing { day: Day },
    Ended { outcome: Outcome, last_day: Day },
}

impl From<&Game> for Moment {
    fn from(game: &Game) -> Self {
        let _ = game;
        todo!()
    }
}

/// Something in a response that it must not show at its moment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Leak {
    /// A `[leak:…]` marker, other than the verdict line's own once the game has ended.
    Marker(String),
    /// The word "launderer", which only a caught game may show.
    LaundererRole,
    /// `cash_out`.
    CashOut,
    /// A transaction from a later day.
    FutureTxn(TxnId),
    /// An external account first seen on a later day, or a hidden account.
    FutureAccount(AccountId),
}

/// The leak checks for one scenario.
#[derive(Debug)]
pub struct LeakScanner {}

impl LeakScanner {
    pub fn new(scenario: &Scenario) -> Self {
        let _ = scenario;
        todo!()
    }

    /// Every leak in `json` for a response made at `moment`. Empty means clean.
    pub fn scan(&self, json: &str, moment: Moment) -> Vec<Leak> {
        let _ = (json, moment);
        todo!()
    }
}
