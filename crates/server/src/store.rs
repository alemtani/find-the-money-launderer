//! Every deployed scenario version, loaded, hashed and prepared once at startup
//! (DECISIONS.md, "Contract (M0)": `ScenarioStore`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use game::Prepared;
use scenario::{LoadError, Scenario, ScenarioId};
use sha2::{Digest, Sha256};
use thiserror::Error;

/// SHA-256 of a scenario file's bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContentHash(pub [u8; 32]);

/// One scenario version, ready to serve.
#[derive(Debug)]
pub struct LoadedScenario {
    pub prepared: Arc<Prepared>,
    pub content_hash: ContentHash,
}

impl LoadedScenario {
    pub fn id(&self) -> &ScenarioId {
        &self.prepared.scenario().id
    }

    pub fn version(&self) -> u32 {
        self.prepared.scenario().version
    }
}

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("can't read {path}: {message}")]
    Io { path: String, message: String },
    #[error("{path}: {source}")]
    Load { path: String, source: LoadError },
    #[error("{path} holds scenario {id} version {version}; it belongs at {id}/v{version}.json")]
    Misplaced {
        path: String,
        id: ScenarioId,
        version: u32,
    },
    #[error("no scenario files in {0}")]
    Empty(String),
}

#[derive(Debug, Default)]
pub struct ScenarioStore {
    versions: BTreeMap<(ScenarioId, u32), LoadedScenario>,
}

impl ScenarioStore {
    /// Load every `<dir>/<id>/v<n>.json`. Other files are ignored.
    pub fn load_dir(dir: &Path) -> Result<ScenarioStore, StoreError> {
        let mut versions = BTreeMap::new();
        for path in version_files(dir)? {
            let loaded = load_file(&path)?;
            versions.insert((loaded.id().clone(), loaded.version()), loaded);
        }
        if versions.is_empty() {
            return Err(StoreError::Empty(dir.display().to_string()));
        }
        Ok(ScenarioStore { versions })
    }

    pub fn get(&self, id: &ScenarioId, version: u32) -> Option<&LoadedScenario> {
        self.versions.get(&(id.clone(), version))
    }

    /// The highest loaded version of `id`: the one new games start on.
    pub fn current(&self, id: &ScenarioId) -> Option<&LoadedScenario> {
        self.versions
            .range((id.clone(), 0)..=(id.clone(), u32::MAX))
            .next_back()
            .map(|(_, loaded)| loaded)
    }

    /// The current version of every scenario, by scenario ID.
    pub fn cases(&self) -> impl Iterator<Item = &LoadedScenario> {
        // Versions of one scenario are adjacent and ascending: keep the last of each run.
        let mut iter = self.versions.values().peekable();
        std::iter::from_fn(move || {
            loop {
                let loaded = iter.next()?;
                if iter.peek().is_none_or(|next| next.id() != loaded.id()) {
                    return Some(loaded);
                }
            }
        })
    }

    /// Every loaded version.
    pub fn all(&self) -> impl Iterator<Item = &LoadedScenario> {
        self.versions.values()
    }
}

fn io_error(path: &Path, error: &std::io::Error) -> StoreError {
    StoreError::Io {
        path: path.display().to_string(),
        message: error.to_string(),
    }
}

/// The entries of `dir`, sorted, so loading order and errors don't depend on the file system.
fn entries(dir: &Path) -> Result<Vec<PathBuf>, StoreError> {
    let read = std::fs::read_dir(dir).map_err(|e| io_error(dir, &e))?;
    let mut paths = read
        .map(|entry| entry.map(|e| e.path()).map_err(|e| io_error(dir, &e)))
        .collect::<Result<Vec<_>, _>>()?;
    paths.sort();
    Ok(paths)
}

/// Every `<dir>/<folder>/v<n>.json` file.
fn version_files(dir: &Path) -> Result<Vec<PathBuf>, StoreError> {
    let mut files = Vec::new();
    for folder in entries(dir)?.into_iter().filter(|p| p.is_dir()) {
        files.extend(
            entries(&folder)?
                .into_iter()
                .filter(|p| p.is_file() && file_name(p).is_some_and(is_version_name)),
        );
    }
    Ok(files)
}

fn file_name(path: &Path) -> Option<&str> {
    path.file_name()?.to_str()
}

/// `v` then digits then `.json`.
fn is_version_name(name: &str) -> bool {
    name.strip_prefix('v')
        .and_then(|rest| rest.strip_suffix(".json"))
        .is_some_and(|digits| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
}

/// Read, load and hash one file, and check it sits at `<id>/v<version>.json`. The hash is of
/// the exact text parsed.
fn load_file(path: &Path) -> Result<LoadedScenario, StoreError> {
    let text = std::fs::read_to_string(path).map_err(|e| io_error(path, &e))?;
    let scenario = scenario::from_json(&text).map_err(|source| StoreError::Load {
        path: path.display().to_string(),
        source,
    })?;
    if !is_where_it_belongs(path, &scenario) {
        return Err(StoreError::Misplaced {
            path: path.display().to_string(),
            id: scenario.id,
            version: scenario.version,
        });
    }
    Ok(LoadedScenario {
        content_hash: ContentHash(Sha256::digest(text.as_bytes()).into()),
        prepared: Arc::new(Prepared::new(scenario)),
    })
}

/// At `<id>/v<version>.json`, by the scenario's own ID and version.
fn is_where_it_belongs(path: &Path, scenario: &Scenario) -> bool {
    path.parent().and_then(file_name) == Some(scenario.id.as_str())
        && file_name(path) == Some(&format!("v{}.json", scenario.version))
}
