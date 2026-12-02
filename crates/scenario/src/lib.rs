//! Scenario files: the types, loading and structural validation.
//!
//! A scenario file is the answer key for one case. Real files live in the private admin
//! repository (DESIGN.md §6.9); this repository's tests use `fixtures/scenarios/fixture/v1.json`.

mod load;
mod model;
pub mod money;

pub use load::{LoadError, Problem, SUPPORTED_FORMAT_VERSIONS, from_json, load_file};
pub use model::*;
