use crate::errors::RepositoryError;
use async_trait::async_trait;
use domain::users::{Login, User, UserId};
use thiserror::Error;

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn save(&self, user: &User) -> Result<(), SaveUserError>;
    async fn update(&self, user: &User) -> Result<(), UpdateUserError>;
    async fn find_by_id(&self, id: UserId) -> Result<Option<User>, RepositoryError>;
    async fn find_by_login(&self, login: &Login) -> Result<Option<User>, RepositoryError>;
    async fn find_all(&self) -> Result<Vec<User>, RepositoryError>;
    async fn delete(&self, id: UserId) -> Result<(), DeleteUserError>;
}

#[derive(Debug, Error)]
pub enum SaveUserError {
    #[error("user login already exists")]
    LoginAlreadyExists,

    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

#[derive(Debug, Error)]
pub enum UpdateUserError {
    #[error("user not found")]
    NotFound,

    #[error("user login already exists")]
    LoginAlreadyExists,

    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

#[derive(Debug, Error)]
pub enum DeleteUserError {
    #[error("user not found")]
    NotFound,

    #[error(transparent)]
    Repository(#[from] RepositoryError),
}