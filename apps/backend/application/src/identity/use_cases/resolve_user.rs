use crate::identity::errors::{UserIdentityApplicationError, UserIdentityResult};
use crate::identity::ports::UserIdentityRepository;
use domain::users::UserId;
use std::sync::Arc;
use uuid::Uuid;

pub struct ResolveUserUseCase {
    repository: Arc<dyn UserIdentityRepository>
}

impl ResolveUserUseCase {
    pub fn new(repository: Arc<dyn UserIdentityRepository>) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, cmd: ResolveUserQuery) -> UserIdentityResult<ResolveUserResponse> {
        let user_id = self.repository
            .find_user_id(&cmd.issuer, &cmd.subject)
            .await?
            .ok_or(UserIdentityApplicationError::NotFound)?;

        Ok(user_id.into())
    }
}

#[derive(Debug)]
pub struct ResolveUserQuery {
    pub issuer: String,
    pub subject: String,
}

#[derive(Debug)]
pub struct ResolveUserResponse {
    pub user_id: Uuid,
}

impl From<UserId> for ResolveUserResponse {
    fn from(user_id: UserId) -> Self {
        Self { user_id: user_id.into_uuid() }
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::ports::MockUserIdentityRepository;
    use std::assert_matches;
    use crate::errors::RepositoryError;

    const ISSUER_1: &str = "issuer-1";
    const SUBJECT_1: &str = "subject-1";

    #[tokio::test]
    async fn resolves_a_registered_user() {
        // Arrange
        let user_id = UserId::new();

        let mut repository = MockUserIdentityRepository::new();

        repository
            .expect_find_user_id()
            .once()
            .withf(|iss, sub| iss == ISSUER_1 && sub == SUBJECT_1)
            .returning(move |_, _| {
                Ok(Some(user_id))
            });

        let use_case = ResolveUserUseCase::new(
            Arc::new(repository),
        );

        let query = ResolveUserQuery {
            issuer: ISSUER_1.into(),
            subject: SUBJECT_1.into(),
        };

        // Act
        let response = use_case
            .execute(query)
            .await
            .expect("User resolution should succeed");

        // Assert
        assert_eq!(response.user_id, user_id.into_uuid());
    }

    #[tokio::test]
    async fn return_not_found_when_user_does_not_exist() {
        // Arrange
        let mut repository = MockUserIdentityRepository::new();

        repository
            .expect_find_user_id()
            .once()
            .withf(|iss, sub| iss == ISSUER_1 && sub == SUBJECT_1)
            .returning(|_, _| Ok(None));

        let use_case = ResolveUserUseCase::new(
            Arc::new(repository),
        );

        let query = ResolveUserQuery {
            issuer: ISSUER_1.into(),
            subject: SUBJECT_1.into(),
        };

        // Act
        let result = use_case.execute(query).await;

        // Assert
        assert_matches!(result, Err(UserIdentityApplicationError::NotFound));
    }

    #[tokio::test]
    async fn propagates_repository_errors() {
        // Arrange
        let mut repository = MockUserIdentityRepository::new();

        repository
            .expect_find_user_id()
            .once()
            .withf(|iss, sub| iss == ISSUER_1 && sub == SUBJECT_1)
            .returning(|_, _| {
                Err(RepositoryError::Unexpected {
                    source: "error".into(),
                })
            });

        let use_case = ResolveUserUseCase::new(
            Arc::new(repository),
        );

        let query = ResolveUserQuery {
            issuer: ISSUER_1.into(),
            subject: SUBJECT_1.into(),
        };

        // Act
        let result = use_case.execute(query).await;

        // Assert
        assert_matches!(
            result,
            Err(UserIdentityApplicationError::Repository(
                RepositoryError::Unexpected { .. }
            ))
        );
    }
}