//! `GET /api/v1/scenarios`: the case list (DESIGN.md §6.4). Each case is its scenario's current
//! version; a player's status on it comes from replaying their game.

use axum::Json;
use axum::extract::State;
use game::{Action, Game, GameId, replay};

use crate::api::{CaseList, CaseListItem, CaseStatus};
use crate::app::AppState;
use crate::auth::Player;
use crate::db::{self, StoredGame};
use crate::error::ApiErrorResponse;
use crate::store::{LoadedScenario, ScenarioStore};

pub async fn list_cases(
    State(state): State<AppState>,
    player: Player,
) -> Result<Json<CaseList>, ApiErrorResponse> {
    let games = state
        .db
        .call(move |conn| db::player_games(conn, &player.id))
        .await?;
    let cases = state
        .scenarios
        .cases()
        .map(|loaded| case_item(&state.scenarios, loaded, &games))
        .collect::<Result<_, _>>()?;
    Ok(Json(CaseList { cases }))
}

fn case_item(
    store: &ScenarioStore,
    loaded: &LoadedScenario,
    games: &[StoredGame],
) -> Result<CaseListItem, ApiErrorResponse> {
    let header = loaded.prepared.header();
    let game = games.iter().find(|g| &g.scenario_id == loaded.id());
    Ok(CaseListItem {
        scenario_id: header.scenario_id.clone(),
        title: header.title.clone(),
        bank_name: header.bank_name.clone(),
        country: header.country.clone(),
        status: game.map_or(Ok(CaseStatus::NotStarted), |g| status(store, g))?,
        game_id: game.map(|g| GameId::new(&g.id)),
    })
}

/// Playing or ended, by replaying the game on the version it's pinned to. Startup checked that
/// version is loaded and every stored action was legal when stored, so a failure here means
/// the database was changed by hand.
fn status(store: &ScenarioStore, game: &StoredGame) -> Result<CaseStatus, ApiErrorResponse> {
    let corrupt = |what: String| {
        eprintln!("game {}: {what}", game.id);
        ApiErrorResponse::internal()
    };
    let loaded = store
        .get(&game.scenario_id, game.version)
        .ok_or_else(|| corrupt(format!("version {} isn't loaded", game.version)))?;
    let actions = game
        .actions
        .iter()
        .map(|json| serde_json::from_str::<Action>(json))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| corrupt(format!("unreadable action: {e}")))?;
    match replay(loaded.prepared.scenario(), &actions) {
        Ok(Game::Playing { .. }) => Ok(CaseStatus::Playing),
        Ok(Game::Ended { .. }) => Ok(CaseStatus::Ended),
        Err(rejected) => Err(corrupt(format!("doesn't replay: {rejected:?}"))),
    }
}
