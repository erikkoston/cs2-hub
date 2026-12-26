//! Smoke lineup quiz page.

use dioxus::prelude::*;
use crate::components::{
    navbar::Navbar,
    card::Card,
    badge::{Badge, BadgeVariant},
};

#[component]
pub fn Smokes() -> Element {
    rsx! {
        document::Stylesheet { href: asset!("/assets/css/pages/smokes.css") }

        Navbar {}

        div { class: "page-wrapper",
            div { class: "page-content",

                div { class: "hero",
                    span { class: "hero__eyebrow", "Lineup quiz" }
                    h1 { class: "hero__title",
                        "Smoke "
                        mark { "Lineups" }
                    }
                    p { class: "hero__subtitle",
                        "Click where the smoke lands on the radar and score based on accuracy."
                    }
                }

                Card {
                    div { class: "flex items-center gap-2",
                        Badge { variant: BadgeVariant::Muted, "Mirage" }
                        Badge { variant: BadgeVariant::Success, "A Site" }
                    }
                    p { class: "text-secondary mt-4",
                        "Radar overlay coming soon — scoring logic is ready in "
                        code { "crates/games/smokes" }
                        ", just needs a UI."
                    }
                }
            }
        }
    }
}
