//! Round state machine for the Skin Wordle game.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const MAX_GUESSES: usize = 6;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WordleRound {
    pub target_skin_id: Uuid,
    pub guesses:        Vec<Uuid>,
    pub state:          RoundState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RoundState {
    InProgress,
    Won { attempts: usize },
    Lost,
}

impl WordleRound {
    pub fn new(target_skin_id: Uuid) -> Self {
        Self {
            target_skin_id,
            guesses: Vec::new(),
            state: RoundState::InProgress,
        }
    }

    /// Submit a guess. Returns `Err` if the round is already over.
    pub fn submit_guess(&mut self, skin_id: Uuid) -> Result<(), &'static str> {
        if self.state != RoundState::InProgress {
            return Err("round is already over");
        }
        self.guesses.push(skin_id);
        if skin_id == self.target_skin_id {
            self.state = RoundState::Won { attempts: self.guesses.len() };
        } else if self.guesses.len() >= MAX_GUESSES {
            self.state = RoundState::Lost;
        }
        Ok(())
    }
}
