//! SQLite storage (DESIGN.md §6.6): one connection behind a mutex, used through
//! [`Db::call`] on a blocking thread, the schema's migrations, and the queries.

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use rusqlite::{Connection, OptionalExtension, params};
use scenario::ScenarioId;
use thiserror::Error;

use crate::auth::PlayerId;
use crate::store::ContentHash;

/// The schema, one migration per entry, applied in order. `PRAGMA user_version` counts the
/// ones applied. Never edit an entry once it has shipped; add a new one.
const MIGRATIONS: &[&str] = &[
    // 1: players, scenario versions, games and their actions.
    "CREATE TABLE players (
        id            TEXT PRIMARY KEY,
        token_hash    BLOB NOT NULL UNIQUE,
        created_at    INTEGER NOT NULL,
        last_seen_at  INTEGER NOT NULL
    ) STRICT;
    CREATE TABLE scenario_versions (
        scenario_id   TEXT NOT NULL,
        version       INTEGER NOT NULL,
        content_hash  BLOB NOT NULL,
        loaded_at     INTEGER NOT NULL,
        PRIMARY KEY (scenario_id, version)
    ) STRICT;
    CREATE TABLE games (
        id                TEXT PRIMARY KEY,
        player_id         TEXT NOT NULL REFERENCES players(id) ON DELETE CASCADE,
        scenario_id       TEXT NOT NULL,
        scenario_version  INTEGER NOT NULL,
        created_at        INTEGER NOT NULL,
        last_action_at    INTEGER NOT NULL,
        UNIQUE (player_id, scenario_id),
        FOREIGN KEY (scenario_id, scenario_version) REFERENCES scenario_versions
    ) STRICT;
    CREATE TABLE actions (
        game_id          TEXT NOT NULL REFERENCES games(id) ON DELETE CASCADE,
        seq              INTEGER NOT NULL,
        idempotency_key  TEXT NOT NULL,
        action           TEXT NOT NULL,
        response         TEXT NOT NULL,
        created_at       INTEGER NOT NULL,
        PRIMARY KEY (game_id, seq),
        UNIQUE (game_id, idempotency_key)
    ) STRICT;",
];

#[derive(Debug, Error)]
pub enum DbError {
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
    #[error("the database is at schema version {0}, newer than this server knows")]
    TooNew(u32),
    #[error("a database task failed: {0}")]
    Task(String),
}

#[derive(Clone)]
pub struct Db(Arc<Mutex<Connection>>);

impl Db {
    /// Open (or create) the database at `path` and bring its schema up to date.
    pub fn open(path: &Path) -> Result<Db, DbError> {
        let mut conn = Connection::open(path)?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.query_row("PRAGMA journal_mode = WAL", [], |_| Ok(()))?;
        migrate(&mut conn)?;
        Ok(Db(Arc::new(Mutex::new(conn))))
    }

    /// Run `f` on the connection, on a blocking thread.
    pub async fn call<R, F>(&self, f: F) -> Result<R, DbError>
    where
        R: Send + 'static,
        F: FnOnce(&mut Connection) -> rusqlite::Result<R> + Send + 'static,
    {
        let conn = Arc::clone(&self.0);
        let result = tokio::task::spawn_blocking(move || {
            let mut conn = conn.lock().unwrap_or_else(PoisonError::into_inner);
            f(&mut conn)
        })
        .await
        .map_err(|e| DbError::Task(e.to_string()))?;
        Ok(result?)
    }

    /// Run `f` on the connection on this thread. For startup, before serving.
    pub fn call_now<R>(
        &self,
        f: impl FnOnce(&mut Connection) -> Result<R, DbError>,
    ) -> Result<R, DbError> {
        let mut conn = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        f(&mut conn)
    }
}

fn migrate(conn: &mut Connection) -> Result<(), DbError> {
    let tx = conn.transaction()?;
    let applied: u32 = tx.pragma_query_value(None, "user_version", |r| r.get(0))?;
    let known = u32::try_from(MIGRATIONS.len()).expect("fewer than 2^32 migrations");
    if applied > known {
        return Err(DbError::TooNew(applied));
    }
    for (version, sql) in (1..=known).zip(MIGRATIONS).skip(applied as usize) {
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", version)?;
    }
    tx.commit()?;
    Ok(())
}

pub fn insert_player(
    conn: &Connection,
    id: &PlayerId,
    token_hash: &[u8; 32],
    now: i64,
) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO players (id, token_hash, created_at, last_seen_at) VALUES (?1, ?2, ?3, ?3)",
        params![id.0, token_hash, now],
    )?;
    Ok(())
}

/// The player with this token hash, recorded as seen at `now`.
pub fn touch_player(
    conn: &Connection,
    token_hash: &[u8; 32],
    now: i64,
) -> rusqlite::Result<Option<PlayerId>> {
    conn.query_row(
        "UPDATE players SET last_seen_at = ?1 WHERE token_hash = ?2 RETURNING id",
        params![now, token_hash],
        |r| r.get(0).map(PlayerId),
    )
    .optional()
}

/// The hash recorded for a scenario version, if it has been recorded.
pub fn recorded_hash(
    conn: &Connection,
    id: &ScenarioId,
    version: u32,
) -> rusqlite::Result<Option<ContentHash>> {
    conn.query_row(
        "SELECT content_hash FROM scenario_versions WHERE scenario_id = ?1 AND version = ?2",
        params![id.as_str(), version],
        |r| r.get(0).map(ContentHash),
    )
    .optional()
}

pub fn record_version(
    conn: &Connection,
    id: &ScenarioId,
    version: u32,
    hash: &ContentHash,
    now: i64,
) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO scenario_versions (scenario_id, version, content_hash, loaded_at)
         VALUES (?1, ?2, ?3, ?4)",
        params![id.as_str(), version, hash.0, now],
    )?;
    Ok(())
}

/// Every scenario version some game is pinned to.
pub fn pinned_versions(conn: &Connection) -> rusqlite::Result<Vec<(ScenarioId, u32)>> {
    conn.prepare("SELECT DISTINCT scenario_id, scenario_version FROM games")?
        .query_map([], |r| Ok((ScenarioId(r.get(0)?), r.get(1)?)))?
        .collect()
}

/// A stored game with its actions, as stored (API JSON), in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredGame {
    pub id: String,
    pub scenario_id: ScenarioId,
    pub version: u32,
    pub actions: Vec<String>,
}

/// Every game of `player`, with its actions.
pub fn player_games(conn: &Connection, player: &PlayerId) -> rusqlite::Result<Vec<StoredGame>> {
    let mut games: Vec<StoredGame> = conn
        .prepare("SELECT id, scenario_id, scenario_version FROM games WHERE player_id = ?1")?
        .query_map([&player.0], |r| {
            Ok(StoredGame {
                id: r.get(0)?,
                scenario_id: ScenarioId(r.get(1)?),
                version: r.get(2)?,
                actions: Vec::new(),
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    let mut actions = conn.prepare("SELECT action FROM actions WHERE game_id = ?1 ORDER BY seq")?;
    for game in &mut games {
        game.actions = actions
            .query_map([&game.id], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
    }
    Ok(games)
}
