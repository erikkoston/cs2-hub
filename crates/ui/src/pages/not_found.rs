//! 404 Not Found page.

use dioxus::prelude::*;
use crate::components::{navbar::Navbar, button::{Button, ButtonVariant}};
use crate::routes::Route;

#[component]
pub fn NotFound(route: Vec<String>) -> Element {
    rsx! {
        Navbar {}
        div { class: "page-wrapper",
            div { class: "page-content text-center",
                h1 { class: "hero__title", "404" }
                p { class: "hero__subtitle",
                    "No page at "
                    code { "/{route.join(\"/\")}" }
                }
                div { class: "flex justify-center mt-6",
                    Link { to: Route::Home {},
                        Button { variant: ButtonVariant::Ghost, "← Back to Home" }
                    }
                }
            }
        }
    }
}
