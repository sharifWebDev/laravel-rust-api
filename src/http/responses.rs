//! JSON response shapes. Models are never serialised directly to clients: these structs
//! decide exactly which fields leave the server.

use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{Permission, Role, User};

#[derive(Serialize)]
pub struct UserResponse {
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

impl UserResponse {
    /// `user.roles` (and each role's `permissions`) must have been eager-loaded.
    pub fn from_model(user: User) -> Self {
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

#[derive(Serialize)]
pub struct RoleResponse {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub permissions: Vec<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl RoleResponse {
    /// `role.permissions` must have been eager-loaded.
    pub fn from_model(role: Role) -> Self {
        let mut permissions: Vec<String> = role.permissions.iter().map(|p| p.name.clone()).collect();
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

#[derive(Serialize)]
pub struct PermissionResponse {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl PermissionResponse {
    pub fn from_model(permission: Permission) -> Self {
        Self {
            id: permission.id,
            name: permission.name,
            description: permission.description,
            created_at: permission.created_at,
            updated_at: permission.updated_at,
        }
    }
}

#[derive(Serialize)]
pub struct AuthResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: &'static str,
    pub expires_in_ms: i64,
    pub user: UserResponse,
}

#[derive(Serialize)]
pub struct MessageResponse {
    pub message: &'static str,
}
