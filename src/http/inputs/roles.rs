use laravel::str::Uuid;

use crate::models::{Permission, Role};
use crate::policies::RolePolicy;

#[laravel::input]
#[validate(authorize(RolePolicy::create))]
pub struct CreateRole {
    #[validate(required, min_length(2), max_length(60), regex(r"\A[A-Z][A-Z0-9_]*\z"), unique(Role::name))]
    pub name: String,

    #[validate(max_length(255))]
    pub description: Option<String>,
}

#[laravel::input]
#[validate(authorize(RolePolicy::update))]
pub struct UpdateRole {
    #[validate(required, min_length(2), max_length(60), regex(r"\A[A-Z][A-Z0-9_]*\z"), unique(Role::name, ignore = route("role")))]
    pub name: String,

    #[validate(max_length(255))]
    pub description: Option<String>,
}

#[laravel::input]
#[validate(authorize(RolePolicy::update))]
pub struct AssignPermissions {
    #[validate(required, min_items(1), max_items(500), distinct, each(exists(Permission::id)))]
    pub permission_ids: Vec<Uuid>,
}
