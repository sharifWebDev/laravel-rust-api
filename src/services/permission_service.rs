use laravel::pagination::Paginator;

use crate::errors::ApiError;
use crate::models::Permission;
use crate::repositories::PermissionRepository;

pub struct PermissionService;

impl PermissionService {
    pub async fn paginate(per_page: u64) -> laravel::Result<Paginator<Permission>> {
        PermissionRepository::paginate(per_page).await
    }

    pub async fn create(name: &str, description: &str) -> laravel::Result<Permission> {
        PermissionRepository::create(name, description).await
    }

    pub async fn update(permission: &Permission, name: &str, description: &str) -> laravel::Result<Permission> {
        // Renaming a permission the API itself checks would silently disable an endpoint's authorization.
        if permission.is_system() && permission.name != name {
            return Err(ApiError::ProtectedResource.into());
        }

        PermissionRepository::update(permission.id, name, description).await?;
        PermissionRepository::find_or_fail(permission.id).await
    }

    pub async fn delete(permission: Permission) -> laravel::Result<()> {
        if permission.is_system() {
            return Err(ApiError::ProtectedResource.into());
        }

        PermissionRepository::delete(permission).await
    }
}
