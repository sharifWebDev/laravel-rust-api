use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::prelude::*;
use laravel::time::Dates;

use crate::models::{AccessToken, User};
use crate::services::tokens;

/// Stateless bearer-token authentication: hashes the presented token, finds a live access
/// token, and resolves its owner. Disabled or locked accounts never authenticate, so an
/// administrator's decision takes effect on the very next request.
#[singleton]
pub struct ApiTokens;

impl RequestGuard for ApiTokens {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        let Some(bearer) = request.bearer_token() else {
            return Ok(None);
        };

        let Some(token) = AccessToken::first_where(AccessToken::token_hash.eq(tokens::hash(bearer))).await? else {
            return Ok(None);
        };
        if token.expires_at.is_past() {
            return Ok(None);
        }

        Ok(User::find(token.user_id).await?.filter(User::can_authenticate))
    }
}
