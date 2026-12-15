use laravel::hash::Password;
use laravel::str::Uuid;

use crate::models::{Role, User};
use crate::policies::UserPolicy;

#[laravel::input]
#[validate(authorize(UserPolicy::create))]
pub struct StoreUser {
    #[validate(required, max_length(120))]
    pub full_name: String,

    #[transform(lowercase)]
    #[validate(required, email, max_length(190), unique(User::email))]
    pub email: String,

    #[validate(required, password(min = 8, mixed_case, numbers))]
    pub password: Password,

    #[validate(required, min_items(1), max_items(50), distinct, each(exists(Role::id)))]
    pub role_ids: Vec<Uuid>,
}

/// Profile fields only; password and roles have their own dedicated operations.
#[laravel::input]
#[validate(authorize(UserPolicy::update))]
pub struct UpdateUser {
    #[validate(required, max_length(120))]
    pub full_name: String,

    #[transform(lowercase)]
    #[validate(required, email, max_length(190), unique(User::email, ignore = route("user")))]
    pub email: String,

    pub enabled: bool,
    pub account_non_locked: bool,
}

#[laravel::input]
#[validate(authorize(UserPolicy::update))]
pub struct AssignRoles {
    #[validate(required, min_items(1), max_items(50), distinct, each(exists(Role::id)))]
    pub role_ids: Vec<Uuid>,
}
