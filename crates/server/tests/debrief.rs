//! The M1 debrief stub (DESIGN.md §6.4, DECISIONS.md: "M1's debrief endpoint returns a
//! `DebriefStub`"): `GET /api/v1/games/{id}/debrief`. `409` while the game is playing, the stub
//! once it has ended, ownership `404`. Expected values are from
//! `fixtures/scenarios/fixture/EXPECTED.md` ("Setup": the launderer is C; "The state machine on
//! the fixture") and the verdict lines in `v1.json`, read by hand.

mod common;

use common::{SeedGame, TestServer, seq_uuid};
use reqwest::Response;
use serde_json::{Value, json};

const END_DAY: &str = r#"{"type":"end_day"}"#;
const GIVE_UP: &str = r#"{"type":"give_up"}"#;
const SAR_C: &str = r#"{"type":"file_sar","client":"C","reason":"strangers pay in once"}"#;
const SAR_D: &str = r#"{"type":"file_sar","client":"D","reason":"burst of new senders"}"#;
const SAR_A: &str = r#"{"type":"file_sar","client":"A"}"#;

/// A player (UUID 1) with game `g-1` seeded with `actions`; the player's token.
async fn player_with(s: &TestServer, actions: &[&str]) -> String {
    let token = s.new_player().await;
    s.seed_game(&SeedGame::on_fixture("g-1", &seq_uuid(1), actions));
    token
}

async fn debrief(s: &TestServer, token: &str, id: &str) -> Response {
    s.get_as(&format!("/api/v1/games/{id}/debrief"), token)
        .send()
        .await
        .unwrap()
}

async fn status_and_body(response: Response) -> (u16, Value) {
    let status = response.status().as_u16();
    (status, response.json().await.unwrap())
}

fn error(code: &str, message: &str) -> Value {
    json!({ "code": code, "message": message, "game_id": null, "current_view": null })
}

fn sar(index: u8, day: u8, client: &str, result: &str, reason: Option<&str>) -> Value {
    json!({ "index": index, "day": day, "client": client, "result": result, "reason": reason })
}

/// The stub of game `g-1`, whose launderer is C.
fn stub(outcome: &str, last_day: u8, verdict: &str, sars: Value) -> Value {
    json!({
        "game_id": "g-1",
        "outcome": outcome,
        "last_day": last_day,
        "verdict": { "text": verdict, "gloss": null },
        "launderer": "C",
        "sars": sars,
    })
}

async fn assert_debrief(actions: &[&str], expected: Value) {
    let s = TestServer::start().await;
    let token = player_with(&s, actions).await;
    let got = status_and_body(debrief(&s, &token, "g-1").await).await;
    assert_eq!(got, (200, expected));
}

#[tokio::test]
async fn a_game_still_playing_has_no_debrief_yet() {
    let in_progress = (
        409,
        error(
            "game_in_progress",
            "the debrief opens once the game has ended",
        ),
    );
    for actions in [&[][..], &[END_DAY, SAR_D][..]] {
        let s = TestServer::start().await;
        let token = player_with(&s, actions).await;
        assert_eq!(
            status_and_body(debrief(&s, &token, "g-1").await).await,
            in_progress
        );
    }
}

#[tokio::test]
async fn caught_on_day_2() {
    let sars = json!([sar(1, 2, "C", "launderer", Some("strangers pay in once"))]);
    let expected = stub("caught", 2, "Nicked. [leak:verdict-caught]", sars);
    assert_debrief(&[END_DAY, SAR_C], expected).await;
}

#[tokio::test]
async fn out_of_sars_on_day_3() {
    let sars = json!([
        sar(1, 2, "D", "innocent", Some("burst of new senders")),
        sar(2, 3, "A", "innocent", None),
    ]);
    let expected = stub(
        "out_of_sars",
        3,
        "Wrong 'un. [leak:verdict-out-of-sars]",
        sars,
    );
    assert_debrief(&[END_DAY, SAR_D, SAR_A], expected).await;
}

#[tokio::test]
async fn money_gone_after_day_3() {
    let expected = stub(
        "money_gone",
        3,
        "Done a runner. [leak:verdict-money-gone]",
        json!([]),
    );
    assert_debrief(&[END_DAY, END_DAY, END_DAY], expected).await;
}

#[tokio::test]
async fn gave_up_on_day_2() {
    let expected = stub(
        "gave_up",
        2,
        "Fair enough. [leak:verdict-gave-up]",
        json!([]),
    );
    assert_debrief(&[END_DAY, GIVE_UP], expected).await;
}

#[tokio::test]
async fn the_debrief_needs_a_player_token() {
    let s = TestServer::start().await;
    player_with(&s, &[GIVE_UP]).await;
    let response = s.get("/api/v1/games/g-1/debrief").send().await.unwrap();
    assert_eq!(response.status(), 401);
}

#[tokio::test]
async fn someone_elses_debrief_looks_the_same_as_a_missing_one() {
    let s = TestServer::start().await;
    player_with(&s, &[GIVE_UP]).await;
    let other = s.new_player().await;
    let not_found = (404, error("not_found", "not found"));
    assert_eq!(
        status_and_body(debrief(&s, &other, "g-1").await).await,
        not_found
    );
    assert_eq!(
        status_and_body(debrief(&s, &other, "g-2").await).await,
        not_found
    );
}
