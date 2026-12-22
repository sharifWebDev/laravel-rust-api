use laravel::pagination::Paginator;
use laravel::str::Uuid;

use crate::errors::ApiError;
use crate::models::Role;
use crate::repositories::RoleRepository;

pub struct RoleService;

impl RoleService {
    pub async fn paginate(per_page: u64) -> laravel::Result<Paginator<Role>> {
        RoleRepository::paginate(per_page).await
    }

    pub async fn find(id: Uuid) -> laravel::Result<Role> {
        RoleRepository::find_with_permissions(id).await
    }

    pub async fn create(name: &str, description: &str) -> laravel::Result<Role> {
        let role = RoleRepository::create(name, description).await?;
        Self::find(role.id).await
    }

    pub async fn update(role: &Role, name: &str, description: &str) -> laravel::Result<Role> {
        // Built-in roles are part of the code contract and can't be renamed.
        if role.is_system() && role.name != name {
            return Err(ApiError::ProtectedResource.into());
        }

        RoleRepository::update(role.id, name, description).await?;
        Self::find(role.id).await
    }

    pub async fn assign_permissions(role: &Role, permission_ids: &Vec<Uuid>) -> laravel::Result<Role> {
        RoleRepository::sync_permissions(role, permission_ids).await?;
        Self::find(role.id).await
    }

    pub async fn delete(role: Role) -> laravel::Result<()> {
        if role.is_system() {
            return Err(ApiError::ProtectedResource.into());
        }

        RoleRepository::delete(role).await
    }
}
