use std::fmt;

use laravel::http::StatusCode;

/// Every message the API can send, in one place.
///
/// Controllers, services and error types refer to a variant - nobody writes a message
/// literal at the call site - so wording is consistent, reviewable, and translatable later.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    // Authentication
    Registered,
    LoggedIn,
    TokenRefreshed,
    LoggedOut,
    PasswordChanged,
    ProfileFetched,

    // Users
    UsersFetched,
    UserFetched,
    UserCreated,
    UserUpdated,
    UserRolesAssigned,
    UserDeleted,

    // Roles
    RolesFetched,
    RoleFetched,
    RoleCreated,
    RoleUpdated,
    RolePermissionsAssigned,
    RoleDeleted,

    // Permissions
    PermissionsFetched,
    PermissionFetched,
    PermissionCreated,
    PermissionUpdated,
    PermissionDeleted,

    // Business-rule failures
    InvalidCredentials,
    InvalidRefreshToken,
    AccountDisabled,
    CannotDeleteSelf,
    CannotDisableSelf,
    ProtectedResource,
    MissingDefaultRole,

    // Generic failures (also the fallback for framework-raised errors)
    ValidationFailed,
    BadRequest,
    Unauthenticated,
    Forbidden,
    NotFound,
    MethodNotAllowed,
    TooManyRequests,
    ServerError,
}

impl Message {
    pub const fn text(self) -> &'static str {
        match self {
            Self::Registered => "Registration successful.",
            Self::LoggedIn => "Login successful.",
            Self::TokenRefreshed => "Token refreshed successfully.",
            Self::LoggedOut => "Logged out successfully.",
            Self::PasswordChanged => "Password changed successfully. Please log in again.",
            Self::ProfileFetched => "Profile retrieved successfully.",

            Self::UsersFetched => "Users retrieved successfully.",
            Self::UserFetched => "User retrieved successfully.",
            Self::UserCreated => "User created successfully.",
            Self::UserUpdated => "User updated successfully.",
            Self::UserRolesAssigned => "Roles assigned to the user successfully.",
            Self::UserDeleted => "User deleted successfully.",

            Self::RolesFetched => "Roles retrieved successfully.",
            Self::RoleFetched => "Role retrieved successfully.",
            Self::RoleCreated => "Role created successfully.",
            Self::RoleUpdated => "Role updated successfully.",
            Self::RolePermissionsAssigned => "Permissions assigned to the role successfully.",
            Self::RoleDeleted => "Role deleted successfully.",

            Self::PermissionsFetched => "Permissions retrieved successfully.",
            Self::PermissionFetched => "Permission retrieved successfully.",
            Self::PermissionCreated => "Permission created successfully.",
            Self::PermissionUpdated => "Permission updated successfully.",
            Self::PermissionDeleted => "Permission deleted successfully.",

            Self::InvalidCredentials => "Invalid email or password.",
            Self::InvalidRefreshToken => "The refresh token is invalid, expired or has been revoked.",
            Self::AccountDisabled => "This account has been disabled or locked. Please contact an administrator.",
            Self::CannotDeleteSelf => "You cannot delete your own account.",
            Self::CannotDisableSelf => "You cannot disable or lock your own account.",
            Self::ProtectedResource => "Built-in roles and permissions cannot be renamed or deleted.",
            Self::MissingDefaultRole => "The default role is missing. Run the RBAC seeder.",

            Self::ValidationFailed => "The given data was invalid.",
            Self::BadRequest => "The request could not be processed.",
            Self::Unauthenticated => "Authentication is required to access this resource.",
            Self::Forbidden => "You do not have permission to perform this action.",
            Self::NotFound => "The requested resource was not found.",
            Self::MethodNotAllowed => "This method is not allowed for the requested resource.",
            Self::TooManyRequests => "Too many requests. Please slow down.",
            Self::ServerError => "An unexpected error occurred. Please try again later.",
        }
    }

    /// The generic message for an HTTP status raised by the framework itself
    /// (route misses, model-binding 404s, policy denials, throttling, panics...).
    pub fn for_status(status: StatusCode) -> Self {
        match status.as_u16() {
            400 => Self::BadRequest,
            401 => Self::Unauthenticated,
            403 => Self::Forbidden,
            404 => Self::NotFound,
            405 => Self::MethodNotAllowed,
            422 => Self::ValidationFailed,
            429 => Self::TooManyRequests,
            _ => Self::ServerError,
        }
    }
}

impl fmt::Display for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.text())
    }
}
