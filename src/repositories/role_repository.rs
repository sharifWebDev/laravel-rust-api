use laravel::model::update;
use laravel::model::create;
use laravel::pagination::Paginator;
use laravel::str::Uuid;

use crate::models::Role;

pub struct RoleRepository;

impl RoleRepository {
    pub async fn paginate(per_page: u64) -> laravel::Result<Paginator<Role>> {
        Role::query()
            .with(Role::permissions)
            .order_by(Role::created_at.asc())
            .order_by(Role::id.asc())
            .paginate(per_page)
            .await
    }

    /// The role with its permissions eager-loaded; 404s when missing.
    pub async fn find_with_permissions(id: Uuid) -> laravel::Result<Role> {
        Role::query().with(Role::permissions).find_or_fail(id).await
    }

    pub async fn find_by_name(name: &str) -> laravel::Result<Option<Role>> {
        Role::first_where(Role::name.eq(name)).await
    }

    pub async fn create(name: &str, description: &str) -> laravel::Result<Role> {
        create!(Role { name: name, description: description }).await
    }

    pub async fn update(id: Uuid, name: &str, description: &str) -> laravel::Result<()> {
        update!(Role::query().filter(Role::id.eq(id)) { name: name, description: description }).await?;
        Ok(())
    }

    pub async fn delete(role: Role) -> laravel::Result<()> {
        role.delete().await?;
        Ok(())
    }

    /// Replaces the role's permissions with exactly `permission_ids`.
    pub async fn sync_permissions(role: &Role, permission_ids: &Vec<Uuid>) -> laravel::Result<()> {
        role.permissions().sync(permission_ids).await?;
        Ok(())
    }
}
