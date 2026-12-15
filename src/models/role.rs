use laravel::model::{BelongsToMany, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::Permission;

pub const ADMIN: &str = "ROLE_ADMIN";
pub const USER: &str = "ROLE_USER";

#[model]
pub struct Role {
    pub id: Uuid,
    pub name: String,
    #[default]
    pub description: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub permissions: BelongsToMany<Permission>,
}

impl Role {
    /// Built-in roles are part of the code contract and can't be renamed or deleted.
    pub fn is_system(&self) -> bool {
        self.name == ADMIN || self.name == USER
    }
}
