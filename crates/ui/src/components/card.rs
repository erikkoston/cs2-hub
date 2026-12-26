//! Reusable Card component.

use dioxus::prelude::*;

#[derive(Props, Clone, PartialEq)]
pub struct CardProps {
    #[props(default)]
    pub hoverable: bool,
    #[props(default)]
    pub class: Option<String>,
    pub children: Element,
}

#[component]
pub fn Card(props: CardProps) -> Element {
    let mut class = "card".to_string();
    if props.hoverable {
        class.push_str(" card--hover");
    }
    if let Some(extra) = &props.class {
        class.push(' ');
        class.push_str(extra);
    }

    rsx! {
        div { class: "{class}",
            {props.children}
        }
    }
}
