//! API resources: the exact JSON shape of each model. Models are never serialised
//! directly, so a new column can't leak to clients by accident.

mod auth_resource;
mod permission_resource;
mod role_resource;
mod user_resource;

pub use auth_resource::AuthResource;
pub use permission_resource::PermissionResource;
pub use role_resource::RoleResource;
pub use user_resource::UserResource;
