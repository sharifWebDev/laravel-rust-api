use laravel::model::{create, update};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::RefreshToken;

pub struct RefreshTokenRepository;

impl RefreshTokenRepository {
    pub async fn create(user_id: Uuid, family_id: Uuid, token_hash: &str, expires_at: impl Into<Timestamp>) -> laravel::Result<RefreshToken> {
        create!(RefreshToken {
            user_id: user_id,
            family_id: family_id,
            token_hash: token_hash,
            expires_at: expires_at.into(),
        })
        .await
    }

    pub async fn find_by_hash(token_hash: &str) -> laravel::Result<Option<RefreshToken>> {
        RefreshToken::first_where(RefreshToken::token_hash.eq(token_hash)).await
    }

    /// Marks a *live* token as spent and returns how many rows changed. The condition is part
    /// of the `UPDATE`, so when two requests race with the same token exactly one gets `1`.
    pub async fn spend(id: Uuid) -> laravel::Result<u64> {
        RefreshToken::query()
            .filter(RefreshToken::id.eq(id))
            .filter(RefreshToken::revoked_at.is_null())
            .update()
            .revoked_at(laravel::now())
            .await
    }

    pub async fn revoke_family(family_id: Uuid) -> laravel::Result<()> {
        update!(RefreshToken::query()
            .filter(RefreshToken::family_id.eq(family_id))
            .filter(RefreshToken::revoked_at.is_null()) {
            revoked_at: laravel::now(),
        })
        .await?;
        Ok(())
    }

    pub async fn revoke_all_for_user(user_id: Uuid) -> laravel::Result<()> {
        update!(RefreshToken::query()
            .filter(RefreshToken::user_id.eq(user_id))
            .filter(RefreshToken::revoked_at.is_null()) {
            revoked_at: laravel::now(),
        })
        .await?;
        Ok(())
    }

    /// Returns how many rows were removed.
    pub async fn delete_expired_before(cutoff: impl Into<Timestamp>) -> laravel::Result<u64> {
        let cutoff: Timestamp = cutoff.into();
        RefreshToken::query().filter(RefreshToken::expires_at.lt(cutoff)).delete().await
    }
}
