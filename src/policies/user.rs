use laravel::auth::policy;

use crate::models::{permission, User};
use crate::services::AccessService;

/// Permission-backed abilities for the `users` resource.
pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        AccessService::allows(user, permission::USERS_READ).await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        AccessService::allows(user, permission::USERS_CREATE).await
    }

    pub async fn update(user: &User) -> laravel::Result<bool> {
        AccessService::allows(user, permission::USERS_UPDATE).await
    }

    pub async fn delete(user: &User) -> laravel::Result<bool> {
        AccessService::allows(user, permission::USERS_DELETE).await
    }
}
