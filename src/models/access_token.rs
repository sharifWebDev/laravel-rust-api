use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

/// A short-lived bearer token. Only its SHA-256 hash is stored.
#[model]
pub struct AccessToken {
    pub id: Uuid,
    pub user_id: Uuid,
    pub token_hash: String,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
