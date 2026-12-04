//! `POST /api/v1/players` and the bearer-token extractor (DESIGN.md §6.3–6.4).

mod common;

use common::{START_MS, TestServer, seq_uuid};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// The first token [`common::SeqIds`] makes is 32 bytes of 0x01. In base64url without padding,
/// each 3 bytes 01 01 01 are `AQEB`; the last two bytes 01 01 are `AQE`.
const FIRST_TOKEN: &str = "AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE";

fn unauthorized() -> Value {
    json!({
        "code": "unauthorized",
        "message": "a valid player token is required",
        "game_id": null,
        "current_view": null
    })
}

#[tokio::test]
async fn creating_a_player_returns_a_new_token() {
    let s = TestServer::start().await;
    let response = s.post("/api/v1/players").send().await.unwrap();
    assert_eq!(response.status(), 201);
    let body: Value = response.json().await.unwrap();
    assert_eq!(body, json!({ "player_token": FIRST_TOKEN }));
}

#[tokio::test]
async fn only_the_tokens_hash_is_stored() {
    let s = TestServer::start().await;
    let token = s.new_player().await;
    let rows: Vec<(String, Vec<u8>, i64, i64)> = s
        .db()
        .prepare("SELECT id, token_hash, created_at, last_seen_at FROM players")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let hash = Sha256::digest(token.as_bytes()).to_vec();
    assert_eq!(rows, vec![(seq_uuid(1), hash, START_MS, START_MS)]);
}

#[tokio::test]
async fn each_player_gets_its_own_token() {
    let s = TestServer::start().await;
    let first = s.new_player().await;
    let second = s.new_player().await;
    assert_eq!(first, FIRST_TOKEN);
    // 32 bytes of 0x02: 02 02 02 is `AgIC`, the last two bytes `AgI`.
    assert_eq!(second, "AgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgI");
    let count: i64 = s
        .db()
        .query_row("SELECT count(*) FROM players", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 2);
}

#[tokio::test]
async fn a_request_without_a_token_is_unauthorized() {
    let s = TestServer::start().await;
    let response = s.get("/api/v1/scenarios").send().await.unwrap();
    assert_eq!(response.status(), 401);
    assert_eq!(response.json::<Value>().await.unwrap(), unauthorized());
}

#[tokio::test]
async fn malformed_or_unknown_tokens_are_unauthorized() {
    let s = TestServer::start().await;
    let token = s.new_player().await;
    for header in [
        format!("Basic {token}"),
        format!("Bearer{token}"),
        token.clone(),
        "Bearer ".to_owned(),
        "Bearer".to_owned(),
        "Bearer not-a-token".to_owned(),
        format!("Bearer {token}x"),
    ] {
        let response = s
            .get("/api/v1/scenarios")
            .header("authorization", &header)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 401, "{header}");
        assert_eq!(response.json::<Value>().await.unwrap(), unauthorized());
    }
}

#[tokio::test]
async fn the_scheme_is_case_insensitive() {
    let s = TestServer::start().await;
    let token = s.new_player().await;
    for scheme in ["Bearer", "bearer", "BEARER"] {
        let response = s
            .get("/api/v1/scenarios")
            .header("authorization", format!("{scheme} {token}"))
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 200, "{scheme}");
    }
}

#[tokio::test]
async fn an_authorized_request_records_when_the_player_was_last_seen() {
    let s = TestServer::start().await;
    let token = s.new_player().await;
    s.clock().advance(5_000);
    let response = s.get_as("/api/v1/scenarios", &token).send().await.unwrap();
    assert_eq!(response.status(), 200);
    let (created, seen): (i64, i64) = s
        .db()
        .query_row("SELECT created_at, last_seen_at FROM players", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap();
    assert_eq!((created, seen), (START_MS, START_MS + 5_000));
}

#[tokio::test]
async fn a_token_still_works_after_a_restart() {
    let s = TestServer::start().await;
    let token = s.new_player().await;
    let s = s.restart().await;
    let response = s.get_as("/api/v1/scenarios", &token).send().await.unwrap();
    assert_eq!(response.status(), 200);
}

#[tokio::test]
async fn an_unknown_route_is_a_json_404() {
    let s = TestServer::start().await;
    let response = s.get("/api/v1/nothing-here").send().await.unwrap();
    assert_eq!(response.status(), 404);
    assert_eq!(
        response.json::<Value>().await.unwrap(),
        json!({ "code": "not_found", "message": "not found", "game_id": null, "current_view": null })
    );
}

#[tokio::test]
async fn a_database_failure_is_a_500_without_details() {
    let s = TestServer::start().await;
    s.db().execute_batch("DROP TABLE players").unwrap();
    let response = s.post("/api/v1/players").send().await.unwrap();
    assert_eq!(response.status(), 500);
    assert_eq!(
        response.json::<Value>().await.unwrap(),
        json!({ "code": "internal", "message": "internal error", "game_id": null, "current_view": null })
    );
}
