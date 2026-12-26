# CS2 Hub Minigame Site — Architecture, Stack & Deployment Summary

> **Context for future chats:** This document summarizes the technical decisions, architecture, auth model, database setup, and deployment pipeline for a **Dioxus Fullstack (Rust + Axum) + PostgreSQL** web app offering CS2-themed mini-games (e.g., skin Wordle, smoke lineup quizzes, sound quizzes) with user/admin accounts and saved stats.

---

## 1. Project Concept & Dioxus Fit
* **Goal:** A website offering multiple CS2 gameplay & skin mini-games with user accounts, saved stats, and an admin panel.
* **Why Dioxus works well:**
  * Compiles UI to **WebAssembly (Wasm)** with React-like ergonomics (`rsx!`) and signals-based state.
  * **Fullstack & SSR:** Built on **Axum** under the hood, providing SSR, hydration, static asset serving, and type-safe `#[server]` functions so frontend and backend share Rust types.
  * **Great fit for:** Wordle/trivia/case-guessing grids, 2D radar/image-based smoke lineup quizzes (SVG/Canvas overlays), audio quizzes (via browser audio APIs / JS interop), and leaderboards.
  * **Tradeoff:** Not a real-time 3D game engine; if 3D movement/physics is ever needed, embed a dedicated `<canvas>`/WebGL/WebGPU layer inside a Dioxus route.
* **Skin Images Strategy:**
  * **Do not** bundle hundreds/thousands of skin images into the Wasm binary or `asset!()`.
  * Host images externally on a **CDN / object storage** (e.g., Cloudflare R2, S3) or pull URLs from community APIs (e.g., ByMykel's CSGO-API) for prototyping, then cache metadata in your DB.
  * Use `loading: "lazy"` and `decoding: "async"` on `<img>` tags; preload the next round's image for timed quizzes.

---

## 2. Core Tech Stack
* **Frontend & RPC:** Dioxus Fullstack (Wasm UI + `#[server]` functions on Axum)
* **Backend / HTTP:** Axum (routing, middleware, Tower layers, extractors, state)
* **Database:** PostgreSQL + **SQLx** (compile-time checked queries, migrations, offline `.sqlx/` mode for CI)
* **Auth & Security:** Server-backed opaque session cookies (`HttpOnly`, `Secure`, `SameSite=Lax/Strict`) + **Argon2id** password hashing + strict server-side RBAC
* **Catalog Ingestion:** Server-side periodic/admin-triggered sync from external CS2 API into `skins_cache` table

---

## 3. Clean Architecture (Ports & Adapters / Hexagonal)
A **Cargo workspace** where dependency arrows point inward toward pure Rust domain crates (never toward Dioxus, Axum, SQLx, or external APIs):

```text
cs2-hub/
├── Cargo.toml                  # workspace members + resolver = "2"
├── crates/
│   ├── domain/                 # Pure Rust: models, rules, daily seeds, scoring, traits (ports)
│   ├── auth-core/              # Pure auth logic + traits (password hashing, RBAC policies)
│   ├── games/
│   │   ├── wordle/             # Skin Wordle rules, guess evaluation, round state machine
│   │   └── smokes/             # Lineup validation, coordinate tolerances, map types
│   ├── db-postgres/            # Adapter: SQLx + PostgreSQL repos + migrations/
│   ├── catalog-api/            # Adapter: external CS2 API client, caching, image URL mapping
│   ├── ui/                     # Dioxus components, routes, views (NO sqlx, NO argon2)
│   └── server/                 # Composition root: Axum router, state, cookies, #[server] wiring
```

### Key Rules
* **`domain` & `games/*`:** Zero framework/DB/HTTP dependencies. Compile to both `wasm32` and native Linux; easy to unit-test.
* **`ui`:** Depends only on `domain`, `games/*`, and `dioxus`. Never imports `sqlx` or touches raw SQL/cookies.
* **`db-postgres` & `catalog-api`:** Implement traits defined in `domain` (e.g., `StatsRepository`, `SkinCatalogProvider`). Swapping Postgres or the CS2 API only touches the adapter crate.
* **`server`:** Wires concrete adapters into Axum `AppState`, mounts `dioxus::server::router(app)`, and keeps `#[server]` handlers thin.
* **DTO separation:** Never leak `password_hash` or internal DB row structs into `ui`.

---

## 4. PostgreSQL Setup & Feature Gating
* **Local Dev DB:** Run Postgres in Docker (`postgres:16` on port `5432`) with a `.env` file (`DATABASE_URL=postgres://...`, gitignored).
* **Feature Gating (Critical for Dioxus):** Keep `sqlx` and `dotenvy` behind the `server` feature so client Wasm builds don't fail:
  ```toml
  [dependencies]
  sqlx = { version = "0.8", optional = true, features = [
    "runtime-tokio-rustls", "postgres", "macros", "chrono", "uuid"
  ] }
  dotenvy = { version = "0.15", optional = true }

  [features]
  server = ["dioxus/server", "dep:sqlx", "dep:dotenvy"]
  ```
* **Migrations:** Use `sqlx-cli` (`sqlx migrate add init_schema`, `sqlx migrate run`).
* **Offline CI Builds:** Run `cargo sqlx prepare`, commit `.sqlx/`, and build with `SQLX_OFFLINE=true`.
* **Core Initial Tables:** `users`, `sessions`, `skins_cache`, `lineups`, `game_stats`, `daily_runs`.

---

## 5. Authentication & Security Model
> **Important:** Passwords/credentials are **never** stored in browser cookies. Only a random opaque session token ("coat-check ticket") lives in the cookie.

| Data | Where It Lives |
| :--- | :--- |
| Email / username | PostgreSQL `users` table |
| Password | **Argon2id hash** in PostgreSQL `users` (never plaintext) |
| Session token | Raw random token in **`HttpOnly` cookie**; **SHA-256 hash** in PostgreSQL `sessions` |
| Role (`user` / `admin`) | PostgreSQL `users` table (looked up on server per request) |

* **Cookie attributes:** `HttpOnly`, `Secure` (toggleable for local `http://localhost`), `SameSite=Lax` (or `Strict` for admin endpoints), `Path=/`, TTL + rotation.
* **Admin safety:** Never allow self-registration to set `role = 'admin'`. Bootstrap first admin via CLI/SQL/env-gated seed. Consider TOTP 2FA for admin actions.
* **RBAC & Anti-Cheat:**
  * Dioxus route guards (`/admin`) are UX only; **every** protected `#[server]` function must verify session + role server-side.
  * Track active rounds/seeds and validate attempt counts/timestamps server-side rather than trusting client-sent high scores.
  * Add rate limiting on login/register/stat submission, parameterized SQLx queries, generic login errors, and TLS via Caddy.

---

## 6. Hosting & Deployment (Single VPS + Docker + GitHub Actions)
* **Why NOT GitHub Pages:** GitHub Pages only serves static files (Wasm/HTML/CSS/JS). It cannot run Axum `#[server]` functions, connect to PostgreSQL, or enforce real auth.
* **Recommended VPS (Germany / EU, late-2026 pricing):**
  * **Hetzner Cloud CX23** (Top Pick): x86, 2 vCPU, 4 GB RAM, 40 GB NVMe, 20 TB traffic — **€5.99/mo** incl. IPv4 *(excl. VAT; ~€7.13 incl. 19% VAT)*.
  * **Total realistic budget:** **~€8–€10/month** (VPS + domain + optional backups; SSL via Caddy is free).
* **CI/CD Pipeline (GitHub Actions -> GHCR -> VPS):**
  ```text
  Push to main
    └─ GitHub Actions (native ubuntu-latest x86 runner)
         ├─ Multi-stage Docker build (cargo-chef + dx bundle --web --release + SQLX_OFFLINE=true)
         ├─ Layer caching via Buildx
         └─ Push ghcr.io/<owner>/<repo>:<sha> & :latest
              │
              ▼ (SSH deploy)
           VPS (Hetzner CX23)
              ├─ Caddy (auto HTTPS, reverse proxy -> 127.0.0.1:8080)
              ├─ app container (Dioxus binary + bundled web assets, IP=0.0.0.0, PORT=8080)
              └─ db container (PostgreSQL + named volume + healthcheck)
  ```
* **GitHub Pro (Student Pack):** Includes **3,000 Actions minutes/month** ($18 compute allowance) for private repos, **10 GB Actions cache/repo**, and **1–2 GB shared GHCR/package storage** for private repos (public repos are free). Prune old GHCR tags regularly on private repos.

---

## 7. Local Development Workflow (macOS / Apple Silicon)
* **Daily UI/game coding:** Run `dx serve` natively on macOS for fast hot-reloading.
* **Local Docker testing:** Use Docker Desktop with VirtioFS / Apple Virtualization and allocate 4–6 GB+ RAM so Rust/Wasm linking doesn't OOM.
  * Build **natively as `linux/arm64`** locally (`docker compose up --build`)—avoid forcing `--platform linux/amd64` locally because QEMU emulation is slow.
  * Let **GitHub Actions** (`ubuntu-latest`) build the `linux/amd64` production image for the Hetzner CX23 VPS.
* **Compose networking:** Inside `docker-compose.yml`, `DATABASE_URL` must point to the `db` service hostname (not `localhost`).