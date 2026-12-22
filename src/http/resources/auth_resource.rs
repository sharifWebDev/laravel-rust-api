use serde::Serialize;

use crate::http::resources::UserResource;
use crate::services::{AuthenticatedSession, Session};

#[derive(Serialize)]
pub struct AuthResource {
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: &'static str,
    pub expires_in_ms: i64,
    pub user: UserResource,
}

impl From<AuthenticatedSession> for AuthResource {
    fn from(authenticated: AuthenticatedSession) -> Self {
        let Session { access_token, refresh_token, expires_in_ms } = authenticated.session;

        Self {
            access_token,
            refresh_token,
            token_type: "Bearer",
            expires_in_ms,
            user: authenticated.user.into(),
        }
    }
}
