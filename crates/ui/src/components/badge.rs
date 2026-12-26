//! Reusable Badge component.

use dioxus::prelude::*;

#[derive(Clone, PartialEq)]
pub enum BadgeVariant {
    Primary,
    Success,
    Danger,
    Muted,
    // CS2 rarity tiers
    Consumer,
    Industrial,
    MilSpec,
    Restricted,
    Classified,
    Covert,
    Contraband,
}

impl BadgeVariant {
    fn css_class(&self) -> &'static str {
        match self {
            BadgeVariant::Primary    => "badge badge--primary",
            BadgeVariant::Success    => "badge badge--success",
            BadgeVariant::Danger     => "badge badge--danger",
            BadgeVariant::Muted      => "badge badge--muted",
            BadgeVariant::Consumer   => "badge badge--consumer",
            BadgeVariant::Industrial => "badge badge--industrial",
            BadgeVariant::MilSpec    => "badge badge--milspec",
            BadgeVariant::Restricted => "badge badge--restricted",
            BadgeVariant::Classified => "badge badge--classified",
            BadgeVariant::Covert     => "badge badge--covert",
            BadgeVariant::Contraband => "badge badge--contraband",
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct BadgeProps {
    #[props(default = BadgeVariant::Muted)]
    pub variant: BadgeVariant,
    pub children: Element,
}

#[component]
pub fn Badge(props: BadgeProps) -> Element {
    let class = props.variant.css_class();
    rsx! {
        span { class: "{class}", {props.children} }
    }
}
