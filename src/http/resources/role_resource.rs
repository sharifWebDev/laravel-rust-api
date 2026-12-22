use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::Role;

#[derive(Serialize)]
pub struct RoleResource {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub permissions: Vec<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// `role.permissions` must have been eager-loaded.
impl From<Role> for RoleResource {
    fn from(role: Role) -> Self {
        let mut permissions: Vec<String> = role.permissions.iter().map(|permission| permission.name.clone()).collect();
        permissions.sort();

        Self {
            id: role.id,
            name: role.name,
            description: role.description,
            permissions,
            created_at: role.created_at,
            updated_at: role.updated_at,
        }
    }
}
