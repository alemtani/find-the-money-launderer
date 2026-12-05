//! Writing a joined scenario as `<id>/v<version>.json`, the layout the server loads.

use std::path::{Path, PathBuf};

use scenario::Scenario;

use crate::ExtractError;

/// Lint `scenario`, then write it as `out_dir/<id>/v<version>.json`, creating `<id>/` if missing,
/// and return the written path. Nothing is written when lint finds problems, when the ID can't be
/// a folder name, or when that version's file already exists: a version is never overwritten.
pub fn write_scenario(out_dir: &Path, scenario: &Scenario) -> Result<PathBuf, ExtractError> {
    let _ = (out_dir, scenario);
    todo!()
}
