//! Lineup definition and attempt validation.

use serde::{Deserialize, Serialize};

/// A 2-D coordinate on the radar image (normalised 0.0–1.0).
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Coord {
    pub x: f32,
    pub y: f32,
}

impl Coord {
    fn distance_to(self, other: Coord) -> f32 {
        ((self.x - other.x).powi(2) + (self.y - other.y).powi(2)).sqrt()
    }
}

/// A smoke lineup challenge.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lineup {
    pub id:          uuid::Uuid,
    pub map:         String,
    pub description: String,
    pub target:      Coord,
    /// Maximum allowed distance (normalised units) for a perfect score.
    pub tolerance:   f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttemptResult {
    pub distance: f32,
    pub score:    u32,
    pub perfect:  bool,
}

impl Lineup {
    /// Score a player's attempt. Returns 0–100.
    pub fn evaluate(&self, attempt: Coord) -> AttemptResult {
        let dist = attempt.distance_to(self.target);
        let perfect = dist <= self.tolerance;
        let score = if perfect {
            100
        } else {
            let excess = (dist - self.tolerance).max(0.0);
            let max_excess = self.tolerance * 5.0; // 0 points beyond 5× tolerance
            (100.0 * (1.0 - (excess / max_excess).min(1.0))) as u32
        };
        AttemptResult { distance: dist, score, perfect }
    }
}
