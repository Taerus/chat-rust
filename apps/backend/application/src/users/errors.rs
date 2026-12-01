use thiserror::Error;
use domain::users::UserDomainError;
use crate::errors::RepositoryError;
use crate::users::{DeleteUserError, SaveUserError, UpdateUserError};

#[derive(Debug, Error)]
pub enum UserApplicationError {
    #[error(transparent)]
    Domain(#[from] UserDomainError),

    #[error("a user with this login already exists")]
    LoginAlreadyExists,

    #[error("user not found")]
    NotFound,

    #[error("repository operation failed")]
    Repository(#[from] RepositoryError),
}

impl From<SaveUserError> for UserApplicationError {
    fn from(err: SaveUserError) -> Self {
        match err {
            SaveUserError::LoginAlreadyExists => Self::LoginAlreadyExists,
            SaveUserError::Repository(err) => Self::Repository(err)
        }
    }
}

impl From<UpdateUserError> for UserApplicationError {
    fn from(err: UpdateUserError) -> Self {
        match err {
            UpdateUserError::NotFound => Self::NotFound,
            UpdateUserError::LoginAlreadyExists => Self::LoginAlreadyExists,
            UpdateUserError::Repository(err) => Self::Repository(err)
        }
    }
}

impl From<DeleteUserError> for UserApplicationError {
    fn from(err: DeleteUserError) -> Self {
        match err {
            DeleteUserError::NotFound => Self::NotFound,
            DeleteUserError::Repository(err) => Self::Repository(err)
        }
    }
}

pub type UserResult<T> = Result<T, UserApplicationError>;