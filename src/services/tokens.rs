//! Access- and refresh-token lifecycle: issue, rotate (with reuse detection), revoke.

use laravel::db;
use laravel::model::{create, update};
use laravel::str::{self, Uuid};
use laravel::time::{Dates, ToSpan};
use sha2::{Digest, Sha256};

use crate::config::security::Security;
use crate::models::{AccessToken, RefreshToken, User};

pub struct Session {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in_ms: i64,
}

/// SHA-256 of a token - the only form that is ever stored.
pub fn hash(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}

/// Starts a session for `user` inside the refresh-token family `family_id`.
pub async fn issue(user: &User, family_id: Uuid) -> laravel::Result<Session> {
    let config = laravel::config();
    let security = config.section::<Security>();

    // 64 letters/digits from the OS CSPRNG (~380 bits of entropy).
    let access = str::random(64);
    let refresh = str::random(64);

    create!(AccessToken {
        user_id: user.id,
        token_hash: hash(&access),
        expires_at: laravel::now().plus(security.access_token_ttl_minutes.minutes()),
    })
    .await?;

    create!(RefreshToken {
        user_id: user.id,
        family_id,
        token_hash: hash(&refresh),
        expires_at: laravel::now().plus(security.refresh_token_ttl_days.days()),
    })
    .await?;

    Ok(Session {
        access_token: access,
        refresh_token: refresh,
        expires_in_ms: security.access_token_ttl_minutes * 60_000,
    })
}

pub enum Rotation {
    /// The presented token was live; it is now spent and a fresh pair was issued.
    Rotated(User, Session),
    /// Unknown or expired token.
    Invalid,
    /// An already-used token was replayed: the whole family has been revoked.
    Reused,
    /// The owner is disabled or locked: the family has been revoked.
    Disabled,
}

/// Single-use rotation. Replaying a spent token (which only an attacker holding a stolen
/// copy would do) revokes the entire family, signing out attacker and victim alike.
pub async fn rotate(raw: &str) -> laravel::Result<Rotation> {
    let token_hash = hash(raw);

    // Outcomes are returned (not raised) so the revocations commit with the transaction.
    db::transaction(async |_| {
        let Some(token) = RefreshToken::first_where(RefreshToken::token_hash.eq(&token_hash)).await? else {
            return Ok(Rotation::Invalid);
        };

        if token.revoked_at.is_some() {
            revoke_family(token.family_id).await?;
            revoke_access_tokens(token.user_id).await?;
            return Ok(Rotation::Reused);
        }
        if token.expires_at.is_past() {
            return Ok(Rotation::Invalid);
        }

        let Some(user) = User::find(token.user_id).await? else {
            return Ok(Rotation::Invalid);
        };
        if !user.can_authenticate() {
            revoke_family(token.family_id).await?;
            return Ok(Rotation::Disabled);
        }

        let family_id = token.family_id;
        // Conditional update: if two requests race with the same token, exactly one wins.
        let spent = RefreshToken::query()
            .filter(RefreshToken::id.eq(token.id))
            .filter(RefreshToken::revoked_at.is_null())
            .update()
            .revoked_at(laravel::now())
            .await?;
        if spent == 0 {
            return Ok(Rotation::Invalid);
        }

        let session = issue(&user, family_id).await?;
        Ok(Rotation::Rotated(user, session))
    })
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

/// Ends every session of a user: all refresh tokens revoked, all access tokens deleted.
pub async fn revoke_all(user_id: Uuid) -> laravel::Result<()> {
    update!(RefreshToken::query()
        .filter(RefreshToken::user_id.eq(user_id))
        .filter(RefreshToken::revoked_at.is_null()) {
        revoked_at: laravel::now(),
    })
    .await?;
    revoke_access_tokens(user_id).await
}

pub async fn revoke_access_tokens(user_id: Uuid) -> laravel::Result<()> {
    AccessToken::query().filter(AccessToken::user_id.eq(user_id)).delete().await?;
    Ok(())
}

/// Housekeeping: drop tokens that expired more than a day ago.
pub async fn purge_expired() -> laravel::Result<u64> {
    let cutoff = laravel::now().minus(1.day());
    let access = AccessToken::query().filter(AccessToken::expires_at.lt(cutoff.clone())).delete().await?;
    let refresh = RefreshToken::query().filter(RefreshToken::expires_at.lt(cutoff)).delete().await?;
    Ok(access + refresh)
}
