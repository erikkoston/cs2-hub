//! Smoke lineup quiz page.

use dioxus::prelude::*;
use crate::components::navbar::Navbar;

#[component]
pub fn Smokes() -> Element {
    rsx! {
        Navbar {}
        main {
            h1 { "Smoke Lineups" }
            p { "Click where the smoke lands on the radar!" }
            // TODO: render SVG radar overlay and handle click coordinates
        }
    }
}
