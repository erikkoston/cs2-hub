//! Application routes.
//!
//! Each enum variant maps to a URL path.  The variant name must match the
//! component function name that Dioxus will render for that route.

use dioxus::prelude::*;

use crate::pages::{home::Home, wordle::Wordle, smokes::Smokes, not_found::NotFound, profile::Profile};

#[derive(Clone, Routable, Debug, PartialEq)]
pub enum Route {
    #[route("/")]
    Home {},

    #[route("/wordle")]
    Wordle {},

    #[route("/smokes")]
    Smokes {},

    #[route("/profile")]
    Profile {},

    #[route("/:..route")]
    NotFound { route: Vec<String> },
}
