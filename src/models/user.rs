use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{BelongsToMany, model};
use laravel::str::Uuid;
use laravel::time::{Dates, Timestamp};

use crate::models::Role;

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: Uuid,
    pub full_name: String,
    pub email: String,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[default]
    pub is_active: bool,
    #[default]
    pub is_locked: bool,
    #[default]
    pub failed_login_attempts: i32,
    pub locked_until: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub roles: BelongsToMany<Role>,
}

impl User {
    /// A disabled or locked account is refused everywhere, whatever its credentials.
    pub fn can_authenticate(&self) -> bool {
        self.is_active && !self.is_locked
    }

    /// True while the brute-force lockout window is open.
    pub fn is_temporarily_locked(&self) -> bool {
        self.locked_until.as_ref().is_some_and(|until| until.is_future())
    }
}
