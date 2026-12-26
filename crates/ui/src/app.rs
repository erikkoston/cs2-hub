//! Root Dioxus application component with the router.

use dioxus::prelude::*;
use crate::routes::Route;

#[allow(non_snake_case)]
pub fn App() -> Element {
    rsx! {
        Router::<Route> {}
    }
}
