//! Acting on a game over the API: the action bodies, idempotency keys and a request with both
//! preconditions, shared by the tests that play games.

use reqwest::Response;
use serde_json::{Value, json};

use super::TestServer;

pub fn actions_path(id: &str) -> String {
    format!("/api/v1/games/{id}/actions")
}

pub fn end_day() -> Value {
    json!({ "type": "end_day" })
}

/// An action with both preconditions.
pub async fn act(
    s: &TestServer,
    token: &str,
    id: &str,
    tag: &str,
    key: &str,
    body: &Value,
) -> Response {
    s.post(&actions_path(id))
        .bearer_auth(token)
        .header("if-match", tag)
        .header("idempotency-key", key)
        .json(body)
        .send()
        .await
        .unwrap()
}

pub fn file_sar(client: &str, reason: Option<&str>) -> Value {
    json!({ "type": "file_sar", "client": client, "reason": reason })
}

pub fn give_up() -> Value {
    json!({ "type": "give_up" })
}

/// The `n`th key of a game played step by step: `0000000n-aaaa-4aaa-8aaa-aaaaaaaaaaaa`.
pub fn key(n: u32) -> String {
    format!("{n:08}-aaaa-4aaa-8aaa-aaaaaaaaaaaa")
}
