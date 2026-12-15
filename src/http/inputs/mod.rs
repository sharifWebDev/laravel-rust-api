//! Request inputs: each struct declares its own validation and, where a permission is
//! needed, an `authorize(..)` policy check that runs *before* validation - an unauthorised
//! caller gets a 403 and can't probe uniqueness rules or field formats.

mod auth;
mod permissions;
mod roles;
mod users;

pub use auth::{ChangePassword, Login, Register, TokenInput};
pub use permissions::{CreatePermission, UpdatePermission};
pub use roles::{AssignPermissions, CreateRole, UpdateRole};
pub use users::{AssignRoles, StoreUser, UpdateUser};


/// `?size=` page-size query (the page number itself is read by the paginator).
#[laravel::query]
pub struct PageSize {
    pub size: Option<u64>,
}

impl PageSize {
    /// Clamped to 1..=100 so a client can't ask for an unbounded page.
    pub fn per_page(&self) -> u64 {
        self.size.unwrap_or(20).clamp(1, 100)
    }
}
