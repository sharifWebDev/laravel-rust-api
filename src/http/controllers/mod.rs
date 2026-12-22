//! Controllers: they handle the request - extract and authorize it, delegate to a service,
//! and wrap the result in an API resource and an [`ApiResponse`]. No business rules and no
//! queries live here.

pub mod auth_controller;
pub mod docs_controller;
pub mod permission_controller;
pub mod role_controller;
pub mod user_controller;
