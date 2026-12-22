use laravel::model::create;
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::AccessToken;

pub struct AccessTokenRepository;

impl AccessTokenRepository {
    pub async fn create(user_id: Uuid, token_hash: &str, expires_at: impl Into<Timestamp>) -> laravel::Result<AccessToken> {
        create!(AccessToken { user_id: user_id, token_hash: token_hash, expires_at: expires_at.into() }).await
    }

    pub async fn find_by_hash(token_hash: &str) -> laravel::Result<Option<AccessToken>> {
        AccessToken::first_where(AccessToken::token_hash.eq(token_hash)).await
    }

    pub async fn delete_for_user(user_id: Uuid) -> laravel::Result<()> {
        AccessToken::query().filter(AccessToken::user_id.eq(user_id)).delete().await?;
        Ok(())
    }

    /// Returns how many rows were removed.
    pub async fn delete_expired_before(cutoff: impl Into<Timestamp>) -> laravel::Result<u64> {
        let cutoff: Timestamp = cutoff.into();
        AccessToken::query().filter(AccessToken::expires_at.lt(cutoff)).delete().await
    }
}
