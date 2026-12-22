use laravel::db;
use laravel::hash::{self, Password};
use laravel::str::{self, Uuid};
use laravel::time::{Dates, ToSpan};

use crate::config::security::Security;
use crate::errors::ApiError;
use crate::models::{User, role};
use crate::repositories::{RoleRepository, UserRepository};
use crate::services::{Rotation, Session, TokenService};

/// A user (with roles and permissions loaded) together with the tokens just issued for them.
pub struct AuthenticatedSession {
    pub user: User,
    pub session: Session,
}

pub struct AuthService;

impl AuthService {
    pub async fn register(full_name: &str, email: &str, password: &Password) -> laravel::Result<AuthenticatedSession> {
        // Atomicity: account, role assignment and first session commit together.
        let (user_id, session) = db::transaction(async |_| {
            let user = UserRepository::create(full_name, email, password).await?;

            let default_role = RoleRepository::find_by_name(role::USER)
                .await?
                .ok_or(ApiError::MissingDefaultRole)?;
            UserRepository::attach_role(&user, &default_role).await?;

            let session = TokenService::issue(&user, str::uuid7()).await?;
            Ok((user.id, session))
        })
        .await?;

        Self::authenticated(user_id, session).await
    }

    pub async fn login(email: &str, password: &Password) -> laravel::Result<AuthenticatedSession> {
        let config = laravel::config();
        let security = config.section::<Security>();

        let Some(user) = UserRepository::find_by_email(email).await? else {
            // Burn the same CPU time as a real verification so response timing can't reveal
            // whether this email is registered.
            let _ = hash::make(password).await?;
            return Err(ApiError::InvalidCredentials.into());
        };

        let locked = user.is_temporarily_locked();
        let valid = hash::check(password, &user.password).await;

        if locked {
            // Same generic answer as a wrong password: a lockout is never confirmed to
            // someone who doesn't already hold the correct credentials.
            tracing::warn!(user_id = %user.id, "login attempt while temporarily locked");
            return Err(ApiError::InvalidCredentials.into());
        }

        if !valid {
            Self::register_failed_login(user.id, security).await?;
            return Err(ApiError::InvalidCredentials.into());
        }

        if !user.can_authenticate() {
            return Err(ApiError::AccountDisabled.into());
        }

        if user.failed_login_attempts > 0 || user.locked_until.is_some() {
            UserRepository::reset_failed_logins(user.id).await?;
        }

        let session = db::transaction(async |_| TokenService::issue(&user, str::uuid7()).await).await?;
        Self::authenticated(user.id, session).await
    }

    pub async fn refresh(refresh_token: &str) -> laravel::Result<AuthenticatedSession> {
        match TokenService::rotate(refresh_token).await? {
            Rotation::Rotated(user, session) => Self::authenticated(user.id, session).await,
            Rotation::Disabled => Err(ApiError::AccountDisabled.into()),
            Rotation::Invalid | Rotation::Reused => Err(ApiError::InvalidRefreshToken.into()),
        }
    }

    /// Idempotent: unknown or already-revoked tokens are silently accepted.
    pub async fn logout(refresh_token: &str) -> laravel::Result<()> {
        TokenService::revoke_family_of(refresh_token).await
    }

    pub async fn change_password(user_id: Uuid, new_password: &Password) -> laravel::Result<()> {
        // Atomicity + Consistency: the new credential and the revocation of every old
        // session land together, so no old session survives a password change.
        db::transaction(async |_| {
            UserRepository::set_password(user_id, new_password).await?;
            TokenService::revoke_all(user_id).await
        })
        .await
    }

    pub async fn profile(user_id: Uuid) -> laravel::Result<User> {
        UserRepository::find_with_access(user_id).await
    }

    async fn register_failed_login(user_id: Uuid, security: &Security) -> laravel::Result<()> {
        UserRepository::increment_failed_logins(user_id).await?;

        if UserRepository::failed_login_attempts(user_id).await? >= security.max_failed_logins {
            UserRepository::lock_until(user_id, laravel::now().plus(security.lockout_minutes.minutes())).await?;
        }
        Ok(())
    }

    async fn authenticated(user_id: Uuid, session: Session) -> laravel::Result<AuthenticatedSession> {
        Ok(AuthenticatedSession { user: UserRepository::find_with_access(user_id).await?, session })
    }
}
