use laravel::auth::policy;

use crate::models::{permission, User};
use crate::services::AccessService;

/// Permission-backed abilities for the `roles` resource.
pub struct RolePolicy;

#[policy]
impl RolePolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        AccessService::allows(user, permission::ROLES_READ).await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        AccessService::allows(user, permission::ROLES_CREATE).await
    }

    pub async fn update(user: &User) -> laravel::Result<bool> {
        AccessService::allows(user, permission::ROLES_UPDATE).await
    }

    pub async fn delete(user: &User) -> laravel::Result<bool> {
        AccessService::allows(user, permission::ROLES_DELETE).await
    }
}
