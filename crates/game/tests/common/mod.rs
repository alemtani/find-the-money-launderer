//! Shared by the integration tests: the hand-written fixture, loaded once.

use std::path::Path;
use std::sync::OnceLock;

use scenario::Scenario;

pub fn fixture() -> &'static Scenario {
    static FIXTURE: OnceLock<Scenario> = OnceLock::new();
    FIXTURE.get_or_init(|| {
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/scenarios/fixture/v1.json");
        scenario::load_file(&path).expect("the fixture loads")
    })
}

/// The fixture with its scenario-only view parts built, once.
#[allow(dead_code)] // Not every test binary that shares this module builds views.
pub fn prepared() -> &'static game::Prepared {
    static PREPARED: OnceLock<game::Prepared> = OnceLock::new();
    PREPARED.get_or_init(|| game::Prepared::new(fixture().clone()))
}
