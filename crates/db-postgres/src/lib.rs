//! db-postgres adapter — SQLx + PostgreSQL repository implementations.
//!
//! Only compiled when the `server` feature is enabled, so Wasm builds
//! in the `ui` crate never pull in sqlx.

#[cfg(feature = "server")]
pub mod pool;
#[cfg(feature = "server")]
pub mod repos;
#[cfg(feature = "server")]
pub mod migrations;
