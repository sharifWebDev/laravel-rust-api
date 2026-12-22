//! Business logic. Services enforce the rules (lockout, token rotation, protected roles,
//! "you can't delete yourself"), manage transactions, and call repositories for storage.
//! They know nothing about HTTP requests or JSON.

mod access_service;
mod auth_service;
mod permission_service;
mod role_service;
mod token_service;
mod user_service;

pub use access_service::AccessService;
pub use auth_service::{AuthService, AuthenticatedSession};
pub use permission_service::PermissionService;
pub use role_service::RoleService;
pub use token_service::{Rotation, Session, TokenService};
pub use user_service::UserService;
