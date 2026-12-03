//! Responses are compressed when the client asks (DECISIONS.md: every response carries the
//! whole view, compressed). B4 has no game view yet, so this runs on the case list; B5 adds the
//! same check on `GET /games/{id}`.

mod common;

use std::io::Read;

use common::TestServer;
use serde_json::{Value, json};

fn expected() -> Value {
    json!({ "cases": [{
        "scenario_id": "fixture", "title": "Six on Fixture Street",
        "bank_name": "Fixture Bank", "country": "United Kingdom",
        "status": "not_started", "game_id": null
    }]})
}

async fn fetch(s: &TestServer, token: &str, accept: Option<&str>) -> (Option<String>, Vec<u8>) {
    let mut request = s.get("/api/v1/scenarios").bearer_auth(token);
    if let Some(accept) = accept {
        request = request.header("accept-encoding", accept);
    }
    let response = request.send().await.unwrap();
    assert_eq!(response.status(), 200);
    let encoding = response
        .headers()
        .get("content-encoding")
        .map(|v| v.to_str().unwrap().to_owned());
    (encoding, response.bytes().await.unwrap().to_vec())
}

#[tokio::test]
async fn brotli_when_asked() {
    let s = TestServer::start().await;
    let token = s.new_player().await;
    let (encoding, body) = fetch(&s, &token, Some("br")).await;
    assert_eq!(encoding.as_deref(), Some("br"));
    let mut plain = Vec::new();
    brotli::Decompressor::new(&body[..], 4096)
        .read_to_end(&mut plain)
        .unwrap();
    assert_eq!(serde_json::from_slice::<Value>(&plain).unwrap(), expected());
}

#[tokio::test]
async fn gzip_when_asked() {
    let s = TestServer::start().await;
    let token = s.new_player().await;
    let (encoding, body) = fetch(&s, &token, Some("gzip")).await;
    assert_eq!(encoding.as_deref(), Some("gzip"));
    let mut plain = Vec::new();
    flate2::read::GzDecoder::new(&body[..])
        .read_to_end(&mut plain)
        .unwrap();
    assert_eq!(serde_json::from_slice::<Value>(&plain).unwrap(), expected());
}

#[tokio::test]
async fn plain_when_not_asked() {
    let s = TestServer::start().await;
    let token = s.new_player().await;
    let (encoding, body) = fetch(&s, &token, None).await;
    assert_eq!(encoding, None);
    assert_eq!(serde_json::from_slice::<Value>(&body).unwrap(), expected());
}
