use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

/// Every permission string the API checks. Policies reference these constants, never
/// ad-hoc literals, so a typo is a compile error.
pub const USERS_READ: &str = "users:read";
pub const USERS_CREATE: &str = "users:create";
pub const USERS_UPDATE: &str = "users:update";
pub const USERS_DELETE: &str = "users:delete";
pub const ROLES_READ: &str = "roles:read";
pub const ROLES_CREATE: &str = "roles:create";
pub const ROLES_UPDATE: &str = "roles:update";
pub const ROLES_DELETE: &str = "roles:delete";
pub const PERMISSIONS_READ: &str = "permissions:read";
pub const PERMISSIONS_CREATE: &str = "permissions:create";
pub const PERMISSIONS_UPDATE: &str = "permissions:update";
pub const PERMISSIONS_DELETE: &str = "permissions:delete";

pub const ALL: [&str; 12] = [
    USERS_READ, USERS_CREATE, USERS_UPDATE, USERS_DELETE,
    ROLES_READ, ROLES_CREATE, ROLES_UPDATE, ROLES_DELETE,
    PERMISSIONS_READ, PERMISSIONS_CREATE, PERMISSIONS_UPDATE, PERMISSIONS_DELETE,
];

#[model]
pub struct Permission {
    pub id: Uuid,
    pub name: String,
    #[default]
    pub description: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Permission {
    /// The permissions the API itself checks can't be renamed or deleted:
    /// doing so would silently disable an endpoint's authorization.
    pub fn is_system(&self) -> bool {
        ALL.contains(&self.name.as_str())
    }
}
