-- Migration 1: players, scenario versions, games and their actions (DESIGN.md §6.6).
-- Never edit a migration once it has shipped; add the next numbered file instead.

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
