//! Player profile page — mock data until auth is wired up.

use dioxus::prelude::*;
use crate::components::{
    navbar::Navbar,
    badge::{Badge, BadgeVariant},
};

struct StatItem {
    value: &'static str,
    label: &'static str,
}

struct ActivityItem {
    icon: &'static str,
    title: &'static str,
    sub: &'static str,
    score: &'static str,
}

struct Achievement {
    icon: &'static str,
    title: &'static str,
    desc: &'static str,
    unlocked: bool,
}

#[component]
pub fn Profile() -> Element {
    let stats = [
        StatItem { value: "142",  label: "Games played" },
        StatItem { value: "68%",  label: "Win rate" },
        StatItem { value: "4.2",  label: "Avg guesses" },
        StatItem { value: "#38",  label: "Leaderboard" },
    ];

    let activity = [
        ActivityItem { icon: "🎨", title: "Skin Wordle",    sub: "Guessed in 3 — AK-47 | Redline",           score: "+100" },
        ActivityItem { icon: "💨", title: "Smoke Lineups",  sub: "Mirage A site — 94% accuracy",              score: "+94"  },
        ActivityItem { icon: "🎨", title: "Skin Wordle",    sub: "Failed — M4A4 | Howl",                      score: "+0"   },
        ActivityItem { icon: "💨", title: "Smoke Lineups",  sub: "Inferno B site — 78% accuracy",             score: "+78"  },
        ActivityItem { icon: "🎨", title: "Skin Wordle",    sub: "Guessed in 5 — AWP | Dragon Lore",          score: "+60"  },
    ];

    let achievements = [
        Achievement { icon: "🏆", title: "First Blood",     desc: "Win your first Skin Wordle",           unlocked: true  },
        Achievement { icon: "🔥", title: "On a Streak",     desc: "Win 5 Wordles in a row",               unlocked: true  },
        Achievement { icon: "🎯", title: "Sharpshooter",    desc: "Score 100% on a smoke lineup",         unlocked: true  },
        Achievement { icon: "📚", title: "Skin Expert",     desc: "Guess a skin on the first try",        unlocked: false },
        Achievement { icon: "💎", title: "Covert Collector",desc: "Correctly identify 10 Covert skins",   unlocked: false },
        Achievement { icon: "👑", title: "Top Fragger",     desc: "Reach top 10 on the leaderboard",      unlocked: false },
    ];

    rsx! {
        document::Stylesheet { href: asset!("/assets/css/pages/profile.css") }

        Navbar {}

        div { class: "page-wrapper",

            // Profile header
            div { class: "profile-header",
                div { class: "profile-avatar", "🧑‍💻" }
                div { class: "profile-info",
                    h1 { class: "profile-info__name", "Player_01" }
                    div { class: "profile-info__meta",
                        span { "📅 Joined Dec 2026" }
                        span { "·" }
                        Badge { variant: BadgeVariant::Primary, "Active" }
                    }
                }
            }

            // Stat cards
            div { class: "stat-grid",
                for stat in &stats {
                    div { class: "stat-card",
                        div { class: "stat-card__value", "{stat.value}" }
                        div { class: "stat-card__label", "{stat.label}" }
                    }
                }
            }

            // Two-column: activity + achievements
            div { class: "profile-grid",

                // Recent activity
                div {
                    p { class: "section-title", "Recent Activity" }
                    div { class: "activity-list",
                        for item in &activity {
                            div { class: "activity-item",
                                div { class: "activity-item__icon", "{item.icon}" }
                                div {
                                    div { class: "activity-item__title", "{item.title}" }
                                    div { class: "activity-item__sub",   "{item.sub}"   }
                                }
                                div { class: "activity-item__score", "{item.score}" }
                            }
                        }
                    }
                }

                // Achievements
                div {
                    p { class: "section-title", "Achievements" }
                    div { class: "achievement-list",
                        for ach in &achievements {
                            div {
                                class: if ach.unlocked { "achievement-item" } else { "achievement-item achievement-item--locked" },
                                div { class: "achievement-item__icon", "{ach.icon}" }
                                div {
                                    div { class: "achievement-item__title", "{ach.title}" }
                                    div { class: "achievement-item__desc",  "{ach.desc}"  }
                                }
                            }
                        }
                    }
                }

            }
        }
    }
}
