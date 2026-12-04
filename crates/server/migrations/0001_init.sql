-- Migration 1: players, scenario versions, games and their actions (DESIGN.md §6.6).
-- Never edit a migration once it has shipped; add the next numbered file instead.
--
-- Indexes: every lookup a request makes is served by a primary key or UNIQUE constraint
-- (SQLite indexes both), so there are no separate CREATE INDEX statements:
--   players.token_hash UNIQUE               the bearer-token lookup on every request
--   scenario_versions (scenario_id, version) PK   recording versions at startup
--   games.id PK                             a game by ID and owner (WHERE id = ? AND player_id = ?)
--   games UNIQUE (player_id, scenario_id)   the case list (WHERE player_id = ?), one game per
--                                           scenario, and deleting a player's games
--   actions PK (game_id, seq)               replaying a game in order, deleting its actions
--   actions UNIQUE (game_id, idempotency_key)  a retried action's stored response
-- Two queries scan, on purpose: the pinned-versions check, once at startup; and the inactive-
-- player cleanup (last_seen_at), when it comes. An index on last_seen_at would be rewritten
-- on every authorized request, since each one updates it, to speed up a rare batch job.

CREATE TABLE players (
    id            TEXT PRIMARY KEY,           -- UUID
    token_hash    BLOB NOT NULL UNIQUE,       -- SHA-256 of the player token, never the token
    created_at    INTEGER NOT NULL,           -- Unix milliseconds
    last_seen_at  INTEGER NOT NULL
) STRICT;

CREATE TABLE scenario_versions (
    scenario_id   TEXT NOT NULL,
    version       INTEGER NOT NULL,
    content_hash  BLOB NOT NULL,              -- SHA-256 of the scenario file
    loaded_at     INTEGER NOT NULL,           -- when this version was first loaded
    PRIMARY KEY (scenario_id, version)
) STRICT;

CREATE TABLE games (
    id                TEXT PRIMARY KEY,       -- UUID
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
    seq              INTEGER NOT NULL,        -- 1-based: the game's version after this action
    idempotency_key  TEXT NOT NULL,
    action           TEXT NOT NULL,           -- the Action JSON, as the API takes it
    response         TEXT NOT NULL,           -- the stored 200 body
    created_at       INTEGER NOT NULL,
    PRIMARY KEY (game_id, seq),
    UNIQUE (game_id, idempotency_key)
) STRICT;
