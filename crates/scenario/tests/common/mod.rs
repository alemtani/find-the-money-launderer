//! Helpers shared by the scenario crate's integration tests.

#![allow(dead_code)] // Each test binary uses its own subset.

use std::path::{Path, PathBuf};

use serde_json::Value;

/// The hand-written fixture, `fixtures/scenarios/fixture/v1.json`.
pub fn fixture_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/scenarios/fixture/v1.json")
}

pub fn fixture_text() -> String {
    std::fs::read_to_string(fixture_path()).expect("fixture is readable")
}

pub fn fixture_value() -> Value {
    serde_json::from_str(&fixture_text()).expect("fixture is JSON")
}

/// The transaction with `id` in a scenario's JSON.
pub fn txn<'a>(v: &'a mut Value, id: &str) -> &'a mut Value {
    let i = v["transactions"]
        .as_array()
        .unwrap()
        .iter()
        .position(|t| t["id"] == id)
        .unwrap_or_else(|| panic!("no transaction {id}"));
    &mut v["transactions"][i]
}
