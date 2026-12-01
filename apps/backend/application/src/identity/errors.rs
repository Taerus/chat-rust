use thiserror::Error;
use crate::errors::RepositoryError;

#[derive(Debug, Error)]
pub enum UserIdentityApplicationError {
    #[error("a user identity with this issuer and subject already exists")]
    AlreadyExists,

    #[error("user identity not found")]
    NotFound,

    #[error("repository operation failed")]
    Repository(#[from] RepositoryError),
}

pub type UserIdentityResult<T> = Result<T, UserIdentityApplicationError>;