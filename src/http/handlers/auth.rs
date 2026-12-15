use laravel::auth::Authenticated;
use laravel::db;
use laravel::hash;
use laravel::model::{Relation, create, update};
use laravel::prelude::*;
use laravel::str::{self, Uuid};
use laravel::time::ToSpan;

use crate::config::security::Security;
use crate::http::errors::ApiError;
use crate::http::inputs::{ChangePassword, Login, Register, TokenInput};
use crate::http::responses::{AuthResponse, MessageResponse, UserResponse};
use crate::models::{Role, User, role};
use crate::services::tokens::{self, Rotation, Session};

/// Loads a user with the roles and permissions the response shape needs.
pub async fn load_user(id: Uuid) -> laravel::Result<User> {
    User::query().with(User::roles.with(Role::permissions)).find_or_fail(id).await
}

async fn auth_response(user_id: Uuid, session: Session) -> laravel::Result<AuthResponse> {
    Ok(AuthResponse {
        access_token: session.access_token,
        refresh_token: session.refresh_token,
        token_type: "Bearer",
        expires_in_ms: session.expires_in_ms,
        user: UserResponse::from_model(load_user(user_id).await?),
    })
}

pub async fn register(Valid(input): Valid<Register>) -> laravel::Result<(StatusCode, Json<AuthResponse>)> {
    // Atomicity: account, role assignment and first session commit together.
    let (user_id, session) = db::transaction(async |_| {
        let user = create!(User {
            full_name: &input.full_name,
            email: &input.email,
            password: &input.password,
        })
        .await?;

        let role = Role::first_where(Role::name.eq(role::USER))
            .await?
            .ok_or(ApiError::MissingDefaultRole)?;
        user.roles().attach(&role).await?;

        let session = tokens::issue(&user, str::uuid7()).await?;
        Ok((user.id, session))
    })
    .await?;

    Ok((StatusCode::CREATED, Json(auth_response(user_id, session).await?)))
}

pub async fn login(Valid(input): Valid<Login>) -> laravel::Result<Json<AuthResponse>> {
    let config = laravel::config();
    let security = config.section::<Security>();

    let Some(user) = User::first_where(User::email.eq(&input.email)).await? else {
        // Burn the same CPU time as a real verification so response timing can't reveal
        // whether this email is registered.
        let _ = hash::make(&input.password).await?;
        return Err(ApiError::InvalidCredentials.into());
    };

    let locked = user.is_temporarily_locked();
    let valid = hash::check(&input.password, &user.password).await;

    if locked {
        // Same generic answer as a wrong password: a lockout is never confirmed to
        // someone who doesn't already hold the correct credentials.
        tracing::warn!(user_id = %user.id, "login attempt while temporarily locked");
        return Err(ApiError::InvalidCredentials.into());
    }

    if !valid {
        // The counter is bumped by one atomic UPDATE, so concurrent guesses can't race past the limit.
        update!(User::query().filter(User::id.eq(user.id)) { failed_login_attempts += 1 }).await?;
        let attempts = User::find_or_fail(user.id).await?.failed_login_attempts;
        if attempts >= security.max_failed_logins {
            update!(User::query().filter(User::id.eq(user.id)) {
                locked_until: laravel::now().plus(security.lockout_minutes.minutes()),
            })
            .await?;
        }
        return Err(ApiError::InvalidCredentials.into());
    }

    if !user.can_authenticate() {
        return Err(ApiError::AccountDisabled.into());
    }

    if user.failed_login_attempts > 0 || user.locked_until.is_some() {
        update!(User::query().filter(User::id.eq(user.id)) {
            failed_login_attempts: 0,
            locked_until: None::<laravel::time::Timestamp>,
        })
        .await?;
    }

    let session = db::transaction(async |_| tokens::issue(&user, str::uuid7()).await).await?;
    Ok(Json(auth_response(user.id, session).await?))
}

pub async fn refresh(Valid(input): Valid<TokenInput>) -> laravel::Result<Json<AuthResponse>> {
    match tokens::rotate(&input.refresh_token).await? {
        Rotation::Rotated(user, session) => Ok(Json(auth_response(user.id, session).await?)),
        Rotation::Disabled => Err(ApiError::AccountDisabled.into()),
        Rotation::Invalid | Rotation::Reused => Err(ApiError::InvalidRefreshToken.into()),
    }
}

/// Idempotent: unknown or already-revoked tokens are silently accepted.
pub async fn logout(Valid(input): Valid<TokenInput>) -> laravel::Result<Json<MessageResponse>> {
    let token_hash = tokens::hash(&input.refresh_token);
    if let Some(token) = crate::models::RefreshToken::first_where(crate::models::RefreshToken::token_hash.eq(token_hash)).await? {
        tokens::revoke_family(token.family_id).await?;
    }
    Ok(Json(MessageResponse { message: "Logged out successfully" }))
}

pub async fn me(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<UserResponse>> {
    Ok(Json(UserResponse::from_model(load_user(user.id).await?)))
}

pub async fn change_password(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ChangePassword>,
) -> laravel::Result<Json<MessageResponse>> {
    // Atomicity + Consistency: the new credential and the revocation of every old
    // session land together, so no old session survives a password change.
    db::transaction(async |_| {
        update!(User::query().filter(User::id.eq(user.id)) { password: &input.new_password }).await?;
        tokens::revoke_all(user.id).await
    })
    .await?;

    Ok(Json(MessageResponse { message: "Password changed successfully. Please log in again." }))
}
