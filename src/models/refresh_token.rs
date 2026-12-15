use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

/// A single-use, rotating refresh token. Only its SHA-256 hash is stored.
#[model]
pub struct RefreshToken {
    pub id: Uuid,
    pub user_id: Uuid,
    pub family_id: Uuid,
    pub token_hash: String,
    pub expires_at: Timestamp,
    pub revoked_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
