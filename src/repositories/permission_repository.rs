use laravel::model::{create, update};
use laravel::pagination::Paginator;
use laravel::str::Uuid;

use crate::models::Permission;

pub struct PermissionRepository;

impl PermissionRepository {
    pub async fn paginate(per_page: u64) -> laravel::Result<Paginator<Permission>> {
        Permission::query().order_by(Permission::name.asc()).paginate(per_page).await
    }

    pub async fn find_or_fail(id: Uuid) -> laravel::Result<Permission> {
        Permission::find_or_fail(id).await
    }

    pub async fn find_by_name(name: &str) -> laravel::Result<Option<Permission>> {
        Permission::first_where(Permission::name.eq(name)).await
    }

    pub async fn create(name: &str, description: &str) -> laravel::Result<Permission> {
        create!(Permission { name: name, description: description }).await
    }

    pub async fn update(id: Uuid, name: &str, description: &str) -> laravel::Result<()> {
        update!(Permission::query().filter(Permission::id.eq(id)) { name: name, description: description }).await?;
        Ok(())
    }

    pub async fn delete(permission: Permission) -> laravel::Result<()> {
        permission.delete().await?;
        Ok(())
    }
}
