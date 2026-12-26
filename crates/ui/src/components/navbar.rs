//! Top navigation bar component.

use dioxus::prelude::*;
use crate::routes::Route;

#[component]
pub fn Navbar() -> Element {
    rsx! {
        nav { class: "navbar",
            span { class: "navbar__brand",
                "CS2 "
                span { "Hub" }
            }
            div { class: "navbar__links",
                Link { class: "navbar__link", to: Route::Home {},    "Home" }
                Link { class: "navbar__link", to: Route::Wordle {},  "Skin Wordle" }
                Link { class: "navbar__link", to: Route::Smokes {},  "Smoke Lineups" }
            }
            Link { class: "navbar__link", to: Route::Profile {}, "Profile" }
        }
    }
}
