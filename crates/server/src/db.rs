//! SQLite storage (DESIGN.md §6.6): one connection behind a mutex, used through
//! [`Db::call`] on a blocking thread, the schema's migrations, and the queries.

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use rusqlite::{Connection, OptionalExtension, params};
use scenario::ScenarioId;
use thiserror::Error;

use game::GameId;

use crate::auth::PlayerId;
use crate::store::ContentHash;

/// The schema's migrations, one file each in `crates/server/migrations/`, applied in order.
/// `PRAGMA user_version` counts the ones applied. They're compiled into the binary, so a
/// deployed server never depends on finding files at run time. Never edit one once it has
/// shipped; add the next numbered file and list it here.
const MIGRATIONS: &[&str] = &[include_str!("../migrations/0001_init.sql")];

#[derive(Debug, Error)]
pub enum DbError {
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
    #[error("the database is at schema version {0}, newer than this server knows")]
    TooNew(u32),
    #[error("a database task failed: {0}")]
    Task(String),
}

/// The server's one connection. It's closed when the last clone is dropped: after a graceful
/// shutdown, when `serve` returns and the router holding the app state goes with it. SQLite then
/// checkpoints the write-ahead log into the database file and removes the `-wal` and `-shm` files.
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

    /// Like [`Db::call`], but `f` returns its own error type, so a handler can answer with any
    /// error from inside a transaction.
    pub async fn try_call<R, E, F>(&self, f: F) -> Result<R, E>
    where
        R: Send + 'static,
        E: From<DbError> + Send + 'static,
        F: FnOnce(&mut Connection) -> Result<R, E> + Send + 'static,
    {
        let conn = Arc::clone(&self.0);
        tokio::task::spawn_blocking(move || {
            let mut conn = conn.lock().unwrap_or_else(PoisonError::into_inner);
            f(&mut conn)
        })
        .await
        .map_err(|e| DbError::Task(e.to_string()))?
    }

    /// Run `f` on the connection on this thread. For startup, before serving.
    pub fn call_now<R, E>(&self, f: impl FnOnce(&mut Connection) -> Result<R, E>) -> Result<R, E> {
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

/// `player`'s game `id`, with its actions. Someone else's game is `None`, like a missing one.
pub fn find_game(
    conn: &Connection,
    player: &PlayerId,
    id: &GameId,
) -> rusqlite::Result<Option<StoredGame>> {
    let game = conn
        .query_row(
            "SELECT id, scenario_id, scenario_version FROM games WHERE id = ?1 AND player_id = ?2",
            params![id.0, player.0],
            |r| {
                Ok(StoredGame {
                    id: r.get(0)?,
                    scenario_id: ScenarioId(r.get(1)?),
                    version: r.get(2)?,
                    actions: Vec::new(),
                })
            },
        )
        .optional()?;
    let Some(mut game) = game else {
        return Ok(None);
    };
    game.actions = conn
        .prepare("SELECT action FROM actions WHERE game_id = ?1 ORDER BY seq")?
        .query_map([&game.id], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(Some(game))
}

/// A game to store: new, with no actions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewGame {
    pub id: GameId,
    pub player: PlayerId,
    pub scenario_id: ScenarioId,
    pub version: u32,
    pub now: i64,
}

/// What [`insert_game`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inserted {
    Created,
    /// The player already has this game on the scenario; nothing was stored.
    Exists(GameId),
}

/// Store `game`, unless its player already has a game on its scenario. The UNIQUE constraint on
/// (player, scenario) decides.
pub fn insert_game(conn: &mut Connection, game: &NewGame) -> rusqlite::Result<Inserted> {
    let tx = conn.transaction()?;
    let created = tx
        .query_row(
            "INSERT INTO games (id, player_id, scenario_id, scenario_version, created_at, last_action_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?5)
             ON CONFLICT (player_id, scenario_id) DO NOTHING RETURNING id",
            params![game.id.0, game.player.0, game.scenario_id.as_str(), game.version, game.now],
            |_| Ok(()),
        )
        .optional()?;
    let inserted = match created {
        Some(()) => Inserted::Created,
        None => Inserted::Exists(tx.query_row(
            "SELECT id FROM games WHERE player_id = ?1 AND scenario_id = ?2",
            params![game.player.0, game.scenario_id.as_str()],
            |r| r.get(0).map(GameId),
        )?),
    };
    tx.commit()?;
    Ok(inserted)
}
