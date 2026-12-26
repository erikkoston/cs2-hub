//! Skin Wordle page.

use dioxus::prelude::*;
use crate::components::navbar::Navbar;

#[component]
pub fn Wordle() -> Element {
    rsx! {
        Navbar {}
        main {
            h1 { "Skin Wordle" }
            p { "Guess today's CS2 skin in 6 tries!" }
            // TODO: wire up WordleRound state and GuessHints display
        }
    }
}
