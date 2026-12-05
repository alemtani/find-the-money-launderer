//! Writing a joined scenario as `<id>/v<version>.json`, the layout the server loads.

use std::io::Write;
use std::path::{Path, PathBuf};

use scenario::Scenario;

use crate::ExtractError;

/// Lint `scenario`, then write it as `out_dir/<id>/v<version>.json`, creating `<id>/` if missing,
/// and return the written path. Nothing is written when lint finds problems, when the ID can't be
/// a folder name, or when that version's file already exists: a version is never overwritten.
pub fn write_scenario(out_dir: &Path, scenario: &Scenario) -> Result<PathBuf, ExtractError> {
    let problems = scenario::lint(scenario);
    if !problems.is_empty() {
        return Err(ExtractError::Lint(problems));
    }
    let id = scenario.id.as_str();
    if !is_folder_name(id) {
        return Err(ExtractError::BadScenarioId(id.to_string()));
    }
    // Pretty, in the model's field order (maps are sorted), with a trailing newline, so the same
    // scenario always gives the same bytes. Serialized in full before the file is created.
    let mut json = serde_json::to_string_pretty(scenario).expect("a scenario always serializes");
    json.push('\n');

    let folder = out_dir.join(id);
    let path = folder.join(format!("v{}.json", scenario.version));
    std::fs::create_dir_all(&folder).map_err(io(&folder))?;
    // `create_new` checks and creates in one step, so an existing version is never touched.
    let mut file = match std::fs::File::create_new(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            return Err(ExtractError::VersionExists(path));
        }
        other => other.map_err(io(&path))?,
    };
    file.write_all(json.as_bytes()).map_err(io(&path))?;
    Ok(path)
}

/// Letters, digits, `-` and `_`, and not empty: never `..`, a separator or anything a file
/// system might read differently.
fn is_folder_name(id: &str) -> bool {
    !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// An IO error at `path`.
fn io(path: &Path) -> impl FnOnce(std::io::Error) -> ExtractError {
    let path = path.to_path_buf();
    move |source| ExtractError::Io { path, source }
}
