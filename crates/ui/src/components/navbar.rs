//! Top navigation bar component.

use dioxus::prelude::*;
use crate::routes::Route;

#[component]
pub fn Navbar() -> Element {
    rsx! {
        nav { class: "navbar",
            Link { to: Route::Home {}, "Home" }
            Link { to: Route::Wordle {}, "Skin Wordle" }
            Link { to: Route::Smokes {}, "Smoke Lineups" }
        }
    }
}
