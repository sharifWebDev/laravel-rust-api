use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::User;

#[derive(Serialize)]
pub struct UserResource {
    pub id: Uuid,
    pub full_name: String,
    pub email: String,
    pub enabled: bool,
    pub account_non_locked: bool,
    pub roles: Vec<String>,
    pub permissions: Vec<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// `user.roles` (and each role's `permissions`) must have been eager-loaded.
impl From<User> for UserResource {
    fn from(user: User) -> Self {
        let mut roles: Vec<String> = user.roles.iter().map(|role| role.name.clone()).collect();
        let mut permissions: Vec<String> = user
            .roles
            .iter()
            .flat_map(|role| role.permissions.iter().map(|permission| permission.name.clone()))
            .collect();
        roles.sort();
        permissions.sort();
        permissions.dedup();

        Self {
            id: user.id,
            full_name: user.full_name,
            email: user.email,
            enabled: user.is_active,
            account_non_locked: !user.is_locked,
            roles,
            permissions,
            created_at: user.created_at,
            updated_at: user.updated_at,
        }
    }
}
