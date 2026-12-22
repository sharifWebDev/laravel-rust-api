use laravel::auth::policy;

use crate::models::{permission, User};
use crate::services::AccessService;

/// Permission-backed abilities for the `permissions` resource.
pub struct PermissionPolicy;

#[policy]
impl PermissionPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        AccessService::allows(user, permission::PERMISSIONS_READ).await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        AccessService::allows(user, permission::PERMISSIONS_CREATE).await
    }

    pub async fn update(user: &User) -> laravel::Result<bool> {
        AccessService::allows(user, permission::PERMISSIONS_UPDATE).await
    }

    pub async fn delete(user: &User) -> laravel::Result<bool> {
        AccessService::allows(user, permission::PERMISSIONS_DELETE).await
    }
}
