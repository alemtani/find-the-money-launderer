//! Heuristic baselines (PRD §6): simple strategies that SAR the client with the highest score on
//! days 1 to *d*. A scenario is too easy if any of them picks the launderer on a SAR day, ties
//! included (DECISIONS.md, "Implementation plan (step 4)", A5).

use crate::model::{ClientId, Day, Scenario};

/// A simple strategy: SAR the client with the highest score on days 1 to *d*.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Baseline {
    HighestVolume,
    MostCash,
    MostUniqueCounterparties,
    MostForeignCurrency,
    MostOneOffCounterparties,
}

impl Baseline {
    pub const ALL: [Baseline; 5] = [
        Baseline::HighestVolume,
        Baseline::MostCash,
        Baseline::MostUniqueCounterparties,
        Baseline::MostForeignCurrency,
        Baseline::MostOneOffCounterparties,
    ];

    pub fn name(self) -> &'static str {
        todo!()
    }
}

/// One baseline's scores on days 1 to `day`.
#[derive(Debug, Clone, PartialEq)]
pub struct Ranking {
    pub baseline: Baseline,
    pub day: Day,
    /// Every client's score, in `scenario.clients` order.
    pub scores: Vec<(ClientId, f64)>,
}

impl Ranking {
    /// Who the strategy would SAR: every client tied for the highest score. Empty when the
    /// highest score is 0: the strategy has nothing to go on.
    pub fn top(&self) -> Vec<&ClientId> {
        todo!()
    }
}

/// One baseline's ranking on days 1 to `day`.
pub fn rank(_s: &Scenario, _baseline: Baseline, _day: Day) -> Ranking {
    todo!()
}

/// Every baseline on every SAR day (`first_sar_day` to *k* − 1), by day, then in
/// [`Baseline::ALL`] order.
pub fn rankings(_s: &Scenario) -> Vec<Ranking> {
    todo!()
}
