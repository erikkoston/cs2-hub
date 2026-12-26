-- Migration: 0001_init_schema
-- Run with: sqlx migrate run

CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

CREATE TABLE users (
    id            UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    username      TEXT NOT NULL UNIQUE,
    email         TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    role          TEXT NOT NULL DEFAULT 'user',
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE sessions (
    id           UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id      UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    token_hash   TEXT NOT NULL UNIQUE,
    expires_at   TIMESTAMPTZ NOT NULL,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE skins_cache (
    id         UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    weapon     TEXT NOT NULL,
    name       TEXT NOT NULL,
    rarity     TEXT NOT NULL,
    image_url  TEXT NOT NULL,
    synced_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE lineups (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    map         TEXT NOT NULL,
    description TEXT NOT NULL,
    target_x    REAL NOT NULL,
    target_y    REAL NOT NULL,
    tolerance   REAL NOT NULL DEFAULT 0.03,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE game_stats (
    id         UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id    UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    game       TEXT NOT NULL,
    score      INT  NOT NULL,
    played_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE daily_runs (
    id         UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id    UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    game       TEXT NOT NULL,
    date       DATE NOT NULL,
    completed  BOOLEAN NOT NULL DEFAULT FALSE,
    score      INT,
    UNIQUE(user_id, game, date)
);
