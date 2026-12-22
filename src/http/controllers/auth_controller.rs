use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::enums::Message;
use crate::http::api_response::ApiResponse;
use crate::http::inputs::{ChangePassword, Login, Register, TokenInput};
use crate::http::resources::{AuthResource, UserResource};
use crate::models::User;
use crate::services::AuthService;

pub async fn register(Valid(input): Valid<Register>) -> laravel::Result<ApiResponse<AuthResource>> {
    let session = AuthService::register(&input.full_name, &input.email, &input.password).await?;

    Ok(ApiResponse::created(Message::Registered, session.into()))
}

pub async fn login(Valid(input): Valid<Login>) -> laravel::Result<ApiResponse<AuthResource>> {
    let session = AuthService::login(&input.email, &input.password).await?;

    Ok(ApiResponse::ok(Message::LoggedIn, session.into()))
}

pub async fn refresh(Valid(input): Valid<TokenInput>) -> laravel::Result<ApiResponse<AuthResource>> {
    let session = AuthService::refresh(&input.refresh_token).await?;

    Ok(ApiResponse::ok(Message::TokenRefreshed, session.into()))
}

pub async fn logout(Valid(input): Valid<TokenInput>) -> laravel::Result<ApiResponse<()>> {
    AuthService::logout(&input.refresh_token).await?;

    Ok(ApiResponse::message(Message::LoggedOut))
}

pub async fn me(Authenticated(user): Authenticated<User>) -> laravel::Result<ApiResponse<UserResource>> {
    let profile = AuthService::profile(user.id).await?;

    Ok(ApiResponse::ok(Message::ProfileFetched, profile.into()))
}

pub async fn change_password(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ChangePassword>,
) -> laravel::Result<ApiResponse<()>> {
    AuthService::change_password(user.id, &input.new_password).await?;

    Ok(ApiResponse::message(Message::PasswordChanged))
}
