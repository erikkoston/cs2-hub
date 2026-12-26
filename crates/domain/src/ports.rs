//! Repository / service traits (ports).
//!
//! Adapters in `db-postgres` and `catalog-api` implement these traits;
//! domain code and games only depend on these abstractions.

use crate::models::{GameStats, Skin, User};
use uuid::Uuid;

pub trait StatsRepository: Send + Sync {
    fn save_stats(&self, stats: &GameStats) -> impl std::future::Future<Output = anyhow::Result<()>> + Send;
    fn user_stats(&self, user_id: Uuid) -> impl std::future::Future<Output = anyhow::Result<Vec<GameStats>>> + Send;
}

pub trait SkinCatalogProvider: Send + Sync {
    fn all_skins(&self) -> impl std::future::Future<Output = anyhow::Result<Vec<Skin>>> + Send;
    fn skin_by_id(&self, id: Uuid) -> impl std::future::Future<Output = anyhow::Result<Option<Skin>>> + Send;
}

pub trait UserRepository: Send + Sync {
    fn find_by_username(&self, username: &str) -> impl std::future::Future<Output = anyhow::Result<Option<User>>> + Send;
    fn create(&self, user: &User, password_hash: &str) -> impl std::future::Future<Output = anyhow::Result<()>> + Send;
}
