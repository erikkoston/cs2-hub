//! Server crate — composition root.
//!
//! Wires concrete adapters (db-postgres, catalog-api) into application state,
//! then hands off to the Dioxus fullstack launcher which boots the Axum server.

use ui::App;

fn main() {
    // Load .env (dev only; in production inject env vars directly)
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("server=debug".parse().unwrap())
                .add_directive("info".parse().unwrap()),
        )
        .init();

    // dioxus::launch handles platform detection (web SSR / native / wasm).
    // On the server build it starts the Axum HTTP server on the port
    // configured by DIOXUS_PORT (default 8080).
    dioxus::launch(App);
}
