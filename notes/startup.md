# CS2 Hub — Local Dev Startup Guide

## Prerequisites

Install the Dioxus CLI once if you don't have it already.

```bash
cargo install dioxus-cli
```

---

## 1. Start the dev server

Compiles the app and starts Axum + the Dioxus hot-reload watcher. The UI rebuilds automatically when you edit files under `crates/ui/src/`.

```bash
dx serve --package server
```

The app is now available at **http://localhost:8080**.

---

## When you're ready to add the database

The database layer (`crates/db-postgres`) is stubbed out and not connected yet. Once you start writing real queries you'll need Postgres running and the schema applied.

**1. Install sqlx-cli** — the tool that runs migrations.

```bash
cargo install sqlx-cli --no-default-features --features postgres,rustls
```

**2. Copy the env file** and adjust credentials if needed. The defaults match the Docker Compose setup.

```bash
cp .env.example .env
```

**3. Start Postgres** in the background.

```bash
docker compose up db -d
```

**4. Run migrations** — creates all the tables (`users`, `sessions`, `skins_cache`, `lineups`, `game_stats`, `daily_runs`).

```bash
sqlx migrate run --source crates/db-postgres/migrations
```

---

## Stopping

```bash
# Stop the dev server
Ctrl+C

# Stop and remove the database container (when in use)
docker compose down
```

To also wipe the database volume (full reset):

```bash
docker compose down -v
```
