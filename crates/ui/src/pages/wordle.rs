//! Skin Wordle page.

use dioxus::prelude::*;
use crate::components::{
    navbar::Navbar,
    card::Card,
    badge::{Badge, BadgeVariant},
};

#[component]
pub fn Wordle() -> Element {
    rsx! {
        document::Stylesheet { href: asset!("/assets/css/pages/wordle.css") }

        Navbar {}

        div { class: "page-wrapper",
            div { class: "page-content",

                div { class: "hero",
                    span { class: "hero__eyebrow", "Daily challenge" }
                    h1 { class: "hero__title",
                        "Skin "
                        mark { "Wordle" }
                    }
                    p { class: "hero__subtitle",
                        "Guess today's CS2 skin in 6 tries."
                    }
                }

                Card {
                    div { class: "flex items-center gap-2",
                        Badge { variant: BadgeVariant::Primary, "Round 1" }
                        Badge { variant: BadgeVariant::Muted, "6 guesses left" }
                    }
                    p { class: "text-secondary mt-4",
                        "Game coming soon — the round state machine is ready in "
                        code { "crates/games/wordle" }
                        ", just needs a UI."
                    }
                }
            }
        }
    }
}
