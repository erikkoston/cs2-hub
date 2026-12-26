//! UI crate — Dioxus components, routes, and views.
//!
//! Depends only on `domain`, `games/*`, and `dioxus`. Never imports sqlx.

pub mod app;
pub mod routes;
pub mod components;
pub mod pages;

pub use app::App;
