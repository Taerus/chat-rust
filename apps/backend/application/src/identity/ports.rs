use crate::errors::RepositoryError;
use async_trait::async_trait;
use domain::users::UserId;

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait UserIdentityRepository: Send + Sync {
    async fn find_user_id(
        &self,
        issuer: &str,
        subject: &str,
    ) -> Result<Option<UserId>, RepositoryError>;
}
