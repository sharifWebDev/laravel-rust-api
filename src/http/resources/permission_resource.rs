use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::Permission;

#[derive(Serialize)]
pub struct PermissionResource {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl From<Permission> for PermissionResource {
    fn from(permission: Permission) -> Self {
        Self {
            id: permission.id,
            name: permission.name,
            description: permission.description,
            created_at: permission.created_at,
            updated_at: permission.updated_at,
        }
    }
}
