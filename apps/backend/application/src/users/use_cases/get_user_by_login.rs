use crate::users::{UserApplicationError, UserRepository, UserResult};
use domain::users::{Login, User};
use std::sync::Arc;
use uuid::Uuid;

#[derive(Debug)]
pub struct GetUserByLoginQuery {
    pub login: String,
}

impl From<String> for GetUserByLoginQuery {
    fn from(login: String) -> Self {
        Self { login }
    }
}


#[derive(Debug)]
pub struct GetUserByLoginResponse {
    pub id: Uuid,
    pub login: String,
    pub display_name: String,
}

impl From<User> for GetUserByLoginResponse {
    fn from(user: User) -> Self {
        let (id, login, display_name) = user.into_parts();
        Self {
            id: id.into_uuid(),
            login: login.into_inner(),
            display_name: display_name.into_inner(),
        }
    }
}


pub struct GetUserByLoginUseCase {
    user_repository: Arc<dyn UserRepository>,
}

impl GetUserByLoginUseCase {
    pub fn new(user_repository: Arc<dyn UserRepository>) -> Self {
        Self { user_repository }
    }

    pub async fn execute(&self, query: GetUserByLoginQuery) -> UserResult<GetUserByLoginResponse> {
        let login = Login::parse(query.login)?;

        let user = self.user_repository
            .find_by_login(&login)
            .await?
            .ok_or(UserApplicationError::NotFound)?;

        Ok(user.into())
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::users::MockUserRepository;
    use domain::users::{UserDomainError, UserId};
    use std::assert_matches;
    use crate::errors::RepositoryError;

    #[tokio::test]
    async fn returns_existing_user() {
        // Arrange
        let user_id = UserId::default();

        let user = User::restore(
            user_id,
            "alice".try_into().unwrap(),
            "Alice".try_into().unwrap(),
        );

        let mut repository = MockUserRepository::new();

        repository
            .expect_find_by_login()
            .once()
            .withf(|login| login.as_str() == "alice")
            .return_once(move |_| Ok(Some(user)));

        let use_case = GetUserByLoginUseCase::new(
            Arc::new(repository),
        );

        let query = GetUserByLoginQuery {
            login: "alice".into(),
        };

        // Act
        let response = use_case
            .execute(query)
            .await
            .expect("User fetching should succeed");

        // Assert
        assert_eq!(response.id, user_id.into_uuid());
        assert_eq!(response.login, "alice");
        assert_eq!(response.display_name, "Alice");
    }

    #[tokio::test]
    async fn returns_not_found_when_user_does_not_exist() {
        // Arrange
        let mut repository = MockUserRepository::new();

        repository
            .expect_find_by_login()
            .once()
            .withf(|login| login.as_str() == "alice")
            .returning(|_| Ok(None));

        let use_case = GetUserByLoginUseCase::new(
            Arc::new(repository),
        );

        let query = GetUserByLoginQuery {
            login: "alice".into()
        };

        // Act
        let result = use_case.execute(query).await;

        // Assert
        assert_matches!(result, Err(UserApplicationError::NotFound));
    }

    #[tokio::test]
    async fn returns_domain_error_when_login_is_invalid() {
        // Arrange
        let mut repository = MockUserRepository::new();

        repository
            .expect_find_by_login()
            .never();

        let use_case = GetUserByLoginUseCase::new(
            Arc::new(repository),
        );

        let query = GetUserByLoginQuery {
            login: "".into(),
        };

        // Act
        let result = use_case.execute(query).await;

        // Assert
        assert_matches!(
            result,
            Err(UserApplicationError::Domain(
                UserDomainError::EmptyLogin
            )),
        );
    }

    #[tokio::test]
    async fn propagates_repository_error() {
        // Arrange
        let mut repostiory = MockUserRepository::new();

        repostiory
            .expect_find_by_login()
            .once()
            .returning(|_| {
                Err(RepositoryError::Unavailable {
                    source: "database error".into(),
                })
            });

        let use_case = GetUserByLoginUseCase::new(
            Arc::new(repostiory),
        );

        let query = GetUserByLoginQuery {
            login: "alice".into(),
        };

        // Act
        let result = use_case.execute(query).await;

        // Assert
        assert_matches!(
            result,
            Err(UserApplicationError::Repository(
                RepositoryError::Unavailable { .. }
            ))
        )
    }
}