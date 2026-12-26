//! Home page.

use dioxus::prelude::*;
use crate::components::{
    navbar::Navbar,
    card::Card,
    badge::{Badge, BadgeVariant},
};
use crate::routes::Route;

#[component]
pub fn Home() -> Element {
    rsx! {
        document::Stylesheet { href: asset!("/assets/css/pages/home.css") }

        Navbar {}

        div { class: "page-wrapper",
            div { class: "page-content",

                div { class: "hero",
                    span { class: "hero__eyebrow", "Mini-games" }
                    h1 { class: "hero__title",
                        "CS2 "
                        mark { "Hub" }
                    }
                    p { class: "hero__subtitle",
                        "Test your skin knowledge and smoke lineups."
                    }
                }

                div { class: "game-grid",

                    Link { to: Route::Wordle {},
                        Card { hoverable: true,
                            div { class: "flex flex-col gap-4",
                                div { class: "flex items-center gap-2",
                                    span { class: "game-card__icon", "🎨" }
                                    Badge { variant: BadgeVariant::Primary, "Daily" }
                                }
                                h2 { class: "card__title", "Skin Wordle" }
                                p { class: "card__body",
                                    "Guess today's CS2 skin in 6 tries. Each guess reveals hints about weapon, name, and rarity."
                                }
                            }
                        }
                    }

                    Link { to: Route::Smokes {},
                        Card { hoverable: true,
                            div { class: "flex flex-col gap-4",
                                div { class: "flex items-center gap-2",
                                    span { class: "game-card__icon", "💨" }
                                    Badge { variant: BadgeVariant::Muted, "Quiz" }
                                }
                                h2 { class: "card__title", "Smoke Lineups" }
                                p { class: "card__body",
                                    "Click where the smoke lands on the radar. Score based on how close you get to the perfect position."
                                }
                            }
                        }
                    }

                }
            }
        }
    }
}
