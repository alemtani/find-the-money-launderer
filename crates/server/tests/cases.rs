//! `GET /api/v1/scenarios`: the case list (DESIGN.md §6.4). Expected values are the fixture's
//! case metadata, read off `fixtures/scenarios/fixture/v1.json`.

mod common;

use common::{FIXTURE, Options, SeedGame, TestServer, fixture_with, seq_uuid};
use serde_json::{Value, json};

fn fixture_case(status: &str, game_id: Option<&str>) -> Value {
    json!({
        "scenario_id": "fixture",
        "title": "Six on Fixture Street",
        "bank_name": "Fixture Bank",
        "country": "United Kingdom",
        "status": status,
        "game_id": game_id
    })
}

async fn case_list(s: &TestServer, token: &str) -> Value {
    let response = s
        .get("/api/v1/scenarios")
        .bearer_auth(token)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    response.json().await.unwrap()
}

#[tokio::test]
async fn a_new_player_sees_every_case_not_started() {
    let s = TestServer::start().await;
    let token = s.new_player().await;
    assert_eq!(
        case_list(&s, &token).await,
        json!({ "cases": [fixture_case("not_started", None)] })
    );
}

#[tokio::test]
async fn the_list_never_reveals_a_typology() {
    let s = TestServer::start().await;
    let token = s.new_player().await;
    let text = case_list(&s, &token).await.to_string();
    for word in [
        "typology",
        "fan_in",
        "fan_out",
        "gather_scatter",
        "launderer",
    ] {
        assert!(!text.contains(word), "{word} in {text}");
    }
}

#[tokio::test]
async fn a_game_in_play_shows_as_playing_with_its_id() {
    let s = TestServer::start().await;
    let token = s.new_player().await;
    let player = seq_uuid(1);
    for actions in [&[][..], &[r#"{"type":"end_day"}"#][..]] {
        s.db().execute("DELETE FROM actions", []).unwrap();
        s.db().execute("DELETE FROM games", []).unwrap();
        s.seed_game(&SeedGame {
            id: "g-1",
            player_id: &player,
            scenario_id: "fixture",
            version: 1,
            actions,
        });
        assert_eq!(
            case_list(&s, &token).await,
            json!({ "cases": [fixture_case("playing", Some("g-1"))] }),
            "{actions:?}"
        );
    }
}

#[tokio::test]
async fn an_ended_game_shows_as_ended() {
    let s = TestServer::start().await;
    let token = s.new_player().await;
    let player = seq_uuid(1);
    // EXPECTED.md, state machine: give up ends the game at once; three end days take the
    // fixture (k = 4) past its last day, day 3, so the money is gone.
    let give_up: &[&str] = &[r#"{"type":"give_up"}"#];
    let end_days: &[&str] = &[r#"{"type":"end_day"}"#; 3];
    for actions in [give_up, end_days] {
        s.db().execute("DELETE FROM actions", []).unwrap();
        s.db().execute("DELETE FROM games", []).unwrap();
        s.seed_game(&SeedGame {
            id: "g-1",
            player_id: &player,
            scenario_id: "fixture",
            version: 1,
            actions,
        });
        assert_eq!(
            case_list(&s, &token).await,
            json!({ "cases": [fixture_case("ended", Some("g-1"))] }),
            "{actions:?}"
        );
    }
}

#[tokio::test]
async fn another_players_game_is_not_in_my_list() {
    let s = TestServer::start().await;
    let _first = s.new_player().await;
    let second = s.new_player().await;
    s.seed_game(&SeedGame {
        id: "g-1",
        player_id: &seq_uuid(1),
        scenario_id: "fixture",
        version: 1,
        actions: &[],
    });
    assert_eq!(
        case_list(&s, &second).await,
        json!({ "cases": [fixture_case("not_started", None)] })
    );
}

#[tokio::test]
async fn the_list_shows_each_scenarios_latest_version() {
    let v2 = fixture_with(|f| {
        f["version"] = json!(2);
        f["case"]["title"] = json!("Six on Fixture Street, again");
    });
    let s = TestServer::start_with(Options {
        scenarios: vec![
            ("fixture/v1.json".into(), FIXTURE.into()),
            ("fixture/v2.json".into(), v2),
        ],
        ..Options::default()
    })
    .await;
    let token = s.new_player().await;
    let mut expected = fixture_case("not_started", None);
    expected["title"] = json!("Six on Fixture Street, again");
    assert_eq!(case_list(&s, &token).await, json!({ "cases": [expected] }));
}

#[tokio::test]
async fn a_game_on_an_older_version_still_shows_its_status() {
    let v2 = fixture_with(|f| f["version"] = json!(2));
    let s = TestServer::start_with(Options {
        scenarios: vec![
            ("fixture/v1.json".into(), FIXTURE.into()),
            ("fixture/v2.json".into(), v2),
        ],
        ..Options::default()
    })
    .await;
    let token = s.new_player().await;
    s.seed_game(&SeedGame {
        id: "g-1",
        player_id: &seq_uuid(1),
        scenario_id: "fixture",
        version: 1,
        actions: &[r#"{"type":"give_up"}"#],
    });
    assert_eq!(
        case_list(&s, &token).await,
        json!({ "cases": [fixture_case("ended", Some("g-1"))] })
    );
}

#[tokio::test]
async fn cases_are_listed_by_scenario_id() {
    let other = fixture_with(|f| {
        f["id"] = json!("another");
        f["case"]["title"] = json!("Another Street");
    });
    let s = TestServer::start_with(Options {
        scenarios: vec![
            ("fixture/v1.json".into(), FIXTURE.into()),
            ("another/v1.json".into(), other),
        ],
        ..Options::default()
    })
    .await;
    let token = s.new_player().await;
    s.seed_game(&SeedGame {
        id: "g-1",
        player_id: &seq_uuid(1),
        scenario_id: "fixture",
        version: 1,
        actions: &[],
    });
    let mut another = fixture_case("not_started", None);
    another["scenario_id"] = json!("another");
    another["title"] = json!("Another Street");
    assert_eq!(
        case_list(&s, &token).await,
        json!({ "cases": [another, fixture_case("playing", Some("g-1"))] })
    );
}

#[tokio::test]
async fn a_stored_game_that_no_longer_replays_is_a_server_error() {
    let s = TestServer::start().await;
    let token = s.new_player().await;
    // Two give-ups: the second is rejected (the game has ended), so the stored game is corrupt.
    s.seed_game(&SeedGame {
        id: "g-1",
        player_id: &seq_uuid(1),
        scenario_id: "fixture",
        version: 1,
        actions: &[r#"{"type":"give_up"}"#, r#"{"type":"give_up"}"#],
    });
    let response = s
        .get("/api/v1/scenarios")
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 500);
    assert_eq!(
        response.json::<Value>().await.unwrap(),
        json!({ "code": "internal", "message": "internal error", "game_id": null, "current_view": null })
    );
}

#[tokio::test]
async fn a_stored_action_that_does_not_parse_is_a_server_error() {
    let s = TestServer::start().await;
    let token = s.new_player().await;
    s.seed_game(&SeedGame {
        id: "g-1",
        player_id: &seq_uuid(1),
        scenario_id: "fixture",
        version: 1,
        actions: &[r#"{"type":"dance"}"#],
    });
    let response = s
        .get("/api/v1/scenarios")
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 500);
}
