//! Repository implementations (stubs — fill in with sqlx queries).

use sqlx::PgPool;

pub struct UserRepo {
    pub pool: PgPool,
}

pub struct StatsRepo {
    pub pool: PgPool,
}

pub struct SkinCacheRepo {
    pub pool: PgPool,
}
