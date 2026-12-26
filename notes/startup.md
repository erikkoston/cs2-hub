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
dx serve
```

The app is now available at **http://localhost:8080**.

> **Note on the "address already in use" panic:** This is a known bug in Dioxus 0.7 — `dx` picks a random internal port for proxying, releases it, and the OS sometimes reassigns it before the server binary can bind it. The app recovers and serves fine regardless. If it doesn't recover, run the stop command below and start again.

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

`dx serve` spawns two processes — the `dx` watcher and the compiled `server` binary. If you only hit `Ctrl+C`, the watcher exits but the server binary often keeps running in the background, holding its devtools port. The next start then panics on "address already in use" before recovering.

**Always stop with this:**

```bash
lsof -iTCP -sTCP:LISTEN -P | grep -E "8080|8081" | awk '{print $2}' | xargs kill 2>/dev/null; pkill -f "dx serve" 2>/dev/null
```

If you still see the error on the next start, stale processes from earlier sessions are still running. Find and kill them:

```bash
# See what's holding the ports
lsof -iTCP -sTCP:LISTEN -P | grep server

# Kill every listed PID (replace with actual PIDs from the output above)
kill <pid1> <pid2> ...
```

**Stop the database too** (when in use):

```bash
docker compose down
```

To also wipe the database volume (full reset):

```bash
docker compose down -v
```
