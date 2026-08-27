use thiserror::Error;

#[derive(Clone, Debug, Error, Eq, PartialEq)]
pub enum UserDomainError {
    #[error("login cannot be empty")]
    EmptyLogin,

    #[error("login cannot exceed 20 characters")]
    LoginTooLong,

    #[error("login must be valid")]
    InvalidLogin,

    #[error("display name cannot be empty")]
    EmptyDisplayName,
}

pub type UserDomainResult<T> = Result<T, UserDomainError>;