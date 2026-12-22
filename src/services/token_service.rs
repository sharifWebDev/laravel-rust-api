//! Access- and refresh-token lifecycle: issue, authenticate, rotate (with reuse detection), revoke.

use laravel::db;
use laravel::str::{self, Uuid};
use laravel::time::{Dates, ToSpan};
use sha2::{Digest, Sha256};

use crate::config::security::Security;
use crate::models::User;
use crate::repositories::{AccessTokenRepository, RefreshTokenRepository, UserRepository};

pub struct Session {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in_ms: i64,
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

pub struct TokenService;

impl TokenService {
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

        AccessTokenRepository::create(
            user.id,
            &Self::hash(&access),
            laravel::now().plus(security.access_token_ttl_minutes.minutes()),
        )
        .await?;

        RefreshTokenRepository::create(
            user.id,
            family_id,
            &Self::hash(&refresh),
            laravel::now().plus(security.refresh_token_ttl_days.days()),
        )
        .await?;

        Ok(Session {
            access_token: access,
            refresh_token: refresh,
            expires_in_ms: security.access_token_ttl_minutes * 60_000,
        })
    }

    /// Resolves a bearer token to its owner. Expired tokens and disabled or locked accounts
    /// never authenticate.
    pub async fn authenticate(bearer: &str) -> laravel::Result<Option<User>> {
        let Some(token) = AccessTokenRepository::find_by_hash(&Self::hash(bearer)).await? else {
            return Ok(None);
        };
        if token.expires_at.is_past() {
            return Ok(None);
        }

        Ok(UserRepository::find(token.user_id).await?.filter(User::can_authenticate))
    }

    /// Single-use rotation. Replaying a spent token (which only an attacker holding a stolen
    /// copy would do) revokes the entire family, signing out attacker and victim alike.
    pub async fn rotate(raw: &str) -> laravel::Result<Rotation> {
        let token_hash = Self::hash(raw);

        // Outcomes are returned (not raised) so the revocations commit with the transaction.
        db::transaction(async |_| {
            let Some(token) = RefreshTokenRepository::find_by_hash(&token_hash).await? else {
                return Ok(Rotation::Invalid);
            };

            if token.revoked_at.is_some() {
                RefreshTokenRepository::revoke_family(token.family_id).await?;
                AccessTokenRepository::delete_for_user(token.user_id).await?;
                return Ok(Rotation::Reused);
            }
            if token.expires_at.is_past() {
                return Ok(Rotation::Invalid);
            }

            let Some(user) = UserRepository::find(token.user_id).await? else {
                return Ok(Rotation::Invalid);
            };
            if !user.can_authenticate() {
                RefreshTokenRepository::revoke_family(token.family_id).await?;
                return Ok(Rotation::Disabled);
            }

            // Conditional update: if two requests race with the same token, exactly one wins.
            if RefreshTokenRepository::spend(token.id).await? == 0 {
                return Ok(Rotation::Invalid);
            }

            let session = Self::issue(&user, token.family_id).await?;
            Ok(Rotation::Rotated(user, session))
        })
        .await
    }

    /// Revokes the family a refresh token belongs to. Unknown tokens are ignored (idempotent).
    pub async fn revoke_family_of(raw: &str) -> laravel::Result<()> {
        if let Some(token) = RefreshTokenRepository::find_by_hash(&Self::hash(raw)).await? {
            RefreshTokenRepository::revoke_family(token.family_id).await?;
        }
        Ok(())
    }

    /// Ends every session of a user: all refresh tokens revoked, all access tokens deleted.
    pub async fn revoke_all(user_id: Uuid) -> laravel::Result<()> {
        RefreshTokenRepository::revoke_all_for_user(user_id).await?;
        AccessTokenRepository::delete_for_user(user_id).await
    }

    /// Housekeeping: drop tokens that expired more than a day ago.
    pub async fn purge_expired() -> laravel::Result<u64> {
        let cutoff = laravel::now().minus(1.day());
        let access = AccessTokenRepository::delete_expired_before(cutoff.clone()).await?;
        let refresh = RefreshTokenRepository::delete_expired_before(cutoff).await?;
        Ok(access + refresh)
    }
}
