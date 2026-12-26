//! Per-attribute hint evaluation for Skin Wordle guesses.

use domain::models::Skin;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum HintKind {
    Correct,
    Wrong,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuessHints {
    pub weapon: HintKind,
    pub name:   HintKind,
    pub rarity: HintKind,
}

/// Evaluate a guess against the target skin, returning per-field hints.
pub fn evaluate(guess: &Skin, target: &Skin) -> GuessHints {
    GuessHints {
        weapon: if guess.weapon == target.weapon { HintKind::Correct } else { HintKind::Wrong },
        name:   if guess.name   == target.name   { HintKind::Correct } else { HintKind::Wrong },
        rarity: if guess.rarity == target.rarity { HintKind::Correct } else { HintKind::Wrong },
    }
}
