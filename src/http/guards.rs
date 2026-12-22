use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::prelude::*;

use crate::models::User;
use crate::services::TokenService;

/// Stateless bearer-token authentication: resolves the presented token to an active user.
/// Disabled or locked accounts never authenticate, so an administrator's decision takes
/// effect on the very next request.
#[singleton]
pub struct ApiTokens;

impl RequestGuard for ApiTokens {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        match request.bearer_token() {
            Some(bearer) => TokenService::authenticate(bearer).await,
            None => Ok(None),
        }
    }
}
