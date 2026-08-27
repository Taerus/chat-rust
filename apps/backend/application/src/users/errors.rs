use thiserror::Error;
use domain::users::UserDomainError;

#[derive(Clone, Debug, Error, Eq, PartialEq)]
pub enum UserApplicationError {
    #[error(transparent)]
    Domain(#[from] UserDomainError),

    #[error("a user with this login already exists")]
    AlreadyExists,

    #[error("user not found")]
    NotFound,

    #[error("infrastructure error")]
    Infrastructure(String),
}

pub type UserResult<T> = std::result::Result<T, UserApplicationError>;