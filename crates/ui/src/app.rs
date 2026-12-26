//! Root Dioxus application component with the router.

use dioxus::prelude::*;
use crate::routes::Route;

#[allow(non_snake_case)]
pub fn App() -> Element {
    rsx! {
        document::Stylesheet { href: asset!("/assets/css/tokens.css") }
        document::Stylesheet { href: asset!("/assets/css/reset.css") }
        document::Stylesheet { href: asset!("/assets/css/layout.css") }
        document::Stylesheet { href: asset!("/assets/css/components.css") }
        document::Stylesheet { href: asset!("/assets/css/utilities.css") }
        Router::<Route> {}
    }
}
