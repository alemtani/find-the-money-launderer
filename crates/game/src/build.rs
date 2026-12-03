//! Building the game view (DESIGN.md §6.5) from a game and its scenario.
//!
//! Work that depends only on the scenario (the case header, the client cards) is done once, in
//! [`Prepared::new`]. Each request does only what depends on the game: one [`visible`] call for
//! the day, and the status, SARs, banner and cleared clients from the state.

use scenario::Scenario;

use crate::view::{CaseHeader, ClientView, GameView};
use crate::{Game, GameId};

/// A scenario with the parts of the view that depend only on it, built once per scenario
/// version. The server keeps one per loaded scenario.
#[derive(Debug)]
pub struct Prepared {
    scenario: Scenario,
    header: CaseHeader,
    clients: Vec<ClientView>,
}

impl Prepared {
    /// `scenario` must have come through the loader (see [`crate::released`]).
    pub fn new(scenario: Scenario) -> Self {
        let _ = scenario;
        todo!()
    }

    pub fn scenario(&self) -> &Scenario {
        &self.scenario
    }
}

/// Everything the player can see of `game`. Before the game ends this holds nothing hidden:
/// no launderer, labels, cash-out day or future days. Once it has ended it shows days 1 to the
/// last day played and the verdict line for the outcome; the rest is the debrief's.
pub fn build_view(prepared: &Prepared, game_id: &GameId, game: &Game) -> GameView {
    let _ = (prepared, game_id, game, &prepared.header, &prepared.clients);
    todo!()
}
