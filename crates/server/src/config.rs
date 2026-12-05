//! Server configuration, read from the environment at startup.

use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// `SCENARIOS_DIR`: holds `<id>/v<n>.json` scenario files (DESIGN.md §6.9).
    pub scenarios_dir: PathBuf,
    /// `DATABASE_PATH`: the SQLite file, created if missing.
    pub database_path: PathBuf,
    /// `DEV_MODE`: `1` or `true` turns on dev-only routes (the reset). Off otherwise.
    pub dev_mode: bool,
    /// `WEB_DIR`: the built web app (`web/dist`), served at `/` from the API's origin. Unset or
    /// empty serves no files.
    pub web_dir: Option<PathBuf>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ConfigError {
    #[error("{0} must be set")]
    Missing(&'static str),
}

impl Config {
    /// Read the configuration through `get`, which looks up a variable by name.
    pub fn from_vars(get: impl Fn(&str) -> Option<String>) -> Result<Config, ConfigError> {
        let path = |name: &'static str| {
            get(name)
                .filter(|value| !value.is_empty())
                .map(PathBuf::from)
                .ok_or(ConfigError::Missing(name))
        };
        Ok(Config {
            scenarios_dir: path("SCENARIOS_DIR")?,
            database_path: path("DATABASE_PATH")?,
            dev_mode: matches!(get("DEV_MODE").as_deref(), Some("1" | "true")),
            web_dir: get("WEB_DIR")
                .filter(|value| !value.is_empty())
                .map(PathBuf::from),
        })
    }

    /// Read the configuration from the process environment.
    pub fn from_env() -> Result<Config, ConfigError> {
        Config::from_vars(|name| std::env::var(name).ok())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let pairs: Vec<(String, String)> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        move |name| {
            pairs
                .iter()
                .find(|(k, _)| k == name)
                .map(|(_, v)| v.clone())
        }
    }

    const PATHS: [(&str, &str); 2] = [("SCENARIOS_DIR", "/s"), ("DATABASE_PATH", "/d.sqlite")];

    #[test]
    fn reads_the_paths_and_dev_mode() {
        let config = Config::from_vars(vars(&[PATHS[0], PATHS[1], ("DEV_MODE", "1")]));
        assert_eq!(
            config,
            Ok(Config {
                scenarios_dir: "/s".into(),
                database_path: "/d.sqlite".into(),
                dev_mode: true,
                web_dir: None,
            })
        );
    }

    #[test]
    fn web_dir_is_read_when_set_and_not_empty() {
        for (value, expected) in [
            (Some("/web"), Some(PathBuf::from("/web"))),
            (Some(""), None),
            (None, None),
        ] {
            let mut pairs = PATHS.to_vec();
            pairs.extend(value.map(|v| ("WEB_DIR", v)));
            let config = Config::from_vars(vars(&pairs)).unwrap();
            assert_eq!(config.web_dir, expected, "{value:?}");
        }
    }

    #[test]
    fn dev_mode_is_on_only_for_1_or_true() {
        for (value, on) in [
            (Some("1"), true),
            (Some("true"), true),
            (Some("0"), false),
            (Some("false"), false),
            (Some("yes"), false),
            (Some(""), false),
            (None, false),
        ] {
            let mut pairs = PATHS.to_vec();
            pairs.extend(value.map(|v| ("DEV_MODE", v)));
            let config = Config::from_vars(vars(&pairs)).unwrap();
            assert_eq!(config.dev_mode, on, "{value:?}");
        }
    }

    #[test]
    fn each_path_is_required() {
        assert_eq!(
            Config::from_vars(vars(&[PATHS[1]])),
            Err(ConfigError::Missing("SCENARIOS_DIR"))
        );
        assert_eq!(
            Config::from_vars(vars(&[PATHS[0]])),
            Err(ConfigError::Missing("DATABASE_PATH"))
        );
    }

    #[test]
    fn an_empty_path_counts_as_missing() {
        assert_eq!(
            Config::from_vars(vars(&[("SCENARIOS_DIR", ""), PATHS[1]])),
            Err(ConfigError::Missing("SCENARIOS_DIR"))
        );
    }

    #[test]
    fn the_error_names_the_variable() {
        assert_eq!(
            ConfigError::Missing("DATABASE_PATH").to_string(),
            "DATABASE_PATH must be set"
        );
    }
}
