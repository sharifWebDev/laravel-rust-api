use laravel::errors::Status;

use crate::enums::Message;

/// Deliberate, client-facing failures. Each variant carries its HTTP status and maps to a
/// [`Message`], so the wording lives in the enum and nowhere else.
#[derive(Debug, thiserror::Error, Status)]
pub enum ApiError {
    /// Deliberately vague: never reveals whether the email or the password was wrong.
    #[error("{}", Message::InvalidCredentials)]
    #[status(401)]
    InvalidCredentials,

    #[error("{}", Message::InvalidRefreshToken)]
    #[status(401)]
    InvalidRefreshToken,

    #[error("{}", Message::AccountDisabled)]
    #[status(403)]
    AccountDisabled,

    #[error("{}", Message::CannotDeleteSelf)]
    #[status(400)]
    CannotDeleteSelf,

    #[error("{}", Message::CannotDisableSelf)]
    #[status(400)]
    CannotDisableSelf,

    #[error("{}", Message::ProtectedResource)]
    #[status(400)]
    ProtectedResource,

    #[error("{}", Message::MissingDefaultRole)]
    MissingDefaultRole,
}

impl ApiError {
    pub const fn message(&self) -> Message {
        match self {
            Self::InvalidCredentials => Message::InvalidCredentials,
            Self::InvalidRefreshToken => Message::InvalidRefreshToken,
            Self::AccountDisabled => Message::AccountDisabled,
            Self::CannotDeleteSelf => Message::CannotDeleteSelf,
            Self::CannotDisableSelf => Message::CannotDisableSelf,
            Self::ProtectedResource => Message::ProtectedResource,
            Self::MissingDefaultRole => Message::ServerError,
        }
    }
}
