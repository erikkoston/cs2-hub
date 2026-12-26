//! Home page.

use dioxus::prelude::*;
use crate::components::navbar::Navbar;

#[component]
pub fn Home() -> Element {
    rsx! {
        Navbar {}
        main {
            h1 { "CS2 Hub" }
            p { "Choose a mini-game to play:" }
            ul {
                li { a { href: "/wordle", "🎨 Skin Wordle" } }
                li { a { href: "/smokes", "💨 Smoke Lineups" } }
            }
        }
    }
}
