//! Core domain models shared across the workspace.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ---------------------------------------------------------------------------
// User
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id:         Uuid,
    pub username:   String,
    pub email:      String,
    pub role:       Role,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    User,
    Admin,
}

// ---------------------------------------------------------------------------
// Skin (catalog entry)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Skin {
    pub id:         Uuid,
    pub weapon:     String,
    pub name:       String,
    pub rarity:     String,
    pub image_url:  String,
}

// ---------------------------------------------------------------------------
// Game stats
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameStats {
    pub id:         Uuid,
    pub user_id:    Uuid,
    pub game:       GameKind,
    pub score:      i32,
    pub played_at:  DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameKind {
    Wordle,
    Smokes,
    Sounds,
}
