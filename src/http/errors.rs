use laravel::errors::Status;

/// Deliberate, client-facing failures. Each variant carries its own HTTP status.
#[derive(Debug, thiserror::Error, Status)]
pub enum ApiError {
    /// Deliberately vague: never reveals whether the email or the password was wrong.
    #[error("Invalid email or password.")]
    #[status(401)]
    InvalidCredentials,

    #[error("Refresh token is invalid, expired or has been revoked.")]
    #[status(401)]
    InvalidRefreshToken,

    #[error("This account has been disabled or locked. Please contact an administrator.")]
    #[status(403)]
    AccountDisabled,

    #[error("You cannot delete your own account.")]
    #[status(400)]
    CannotDeleteSelf,

    #[error("You cannot disable or lock your own account.")]
    #[status(400)]
    CannotDisableSelf,

    #[error("Built-in roles and permissions cannot be renamed or deleted.")]
    #[status(400)]
    ProtectedResource,

    #[error("The default role is missing - run the RBAC seeder.")]
    MissingDefaultRole,
}
