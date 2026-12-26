//! 404 Not Found page.

use dioxus::prelude::*;

#[component]
pub fn NotFound(route: Vec<String>) -> Element {
    rsx! {
        main {
            h1 { "404 — Page Not Found" }
            p { "Path: /{route.join(\"/\")}" }
            a { href: "/", "← Back to Home" }
        }
    }
}
