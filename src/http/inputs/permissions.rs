use crate::models::Permission;
use crate::policies::PermissionPolicy;

/// A permission is named `resource:action`, e.g. `reports:read`.
#[laravel::input]
#[validate(authorize(PermissionPolicy::create))]
pub struct CreatePermission {
    #[validate(required, min_length(3), max_length(100), regex(r"\A[a-z]+(:[a-z]+)+\z"), unique(Permission::name))]
    pub name: String,

    #[validate(max_length(255))]
    pub description: Option<String>,
}

#[laravel::input]
#[validate(authorize(PermissionPolicy::update))]
pub struct UpdatePermission {
    #[validate(required, min_length(3), max_length(100), regex(r"\A[a-z]+(:[a-z]+)+\z"), unique(Permission::name, ignore = route("permission")))]
    pub name: String,

    #[validate(max_length(255))]
    pub description: Option<String>,
}
