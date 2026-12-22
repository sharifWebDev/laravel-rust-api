//! Database access. Repositories are the only layer that builds queries or calls model
//! macros; services decide *what* to do, repositories decide *how it is stored*.

mod access_token_repository;
mod permission_repository;
mod refresh_token_repository;
mod role_repository;
mod user_repository;

pub use access_token_repository::AccessTokenRepository;
pub use permission_repository::PermissionRepository;
pub use refresh_token_repository::RefreshTokenRepository;
pub use role_repository::RoleRepository;
pub use user_repository::UserRepository;
