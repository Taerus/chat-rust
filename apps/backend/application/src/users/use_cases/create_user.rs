use crate::users::{UserRepository, UserResult};
use domain::users::{DisplayName, Login, User};
use std::sync::Arc;
use uuid::Uuid;

#[derive(Debug)]
pub struct CreateUserCommand {
    pub login: String,
    pub display_name: String,
}


#[derive(Debug)]
pub struct CreateUserResponse {
    pub id: Uuid,
    pub login: String,
    pub display_name: String,
}

impl From<User> for CreateUserResponse {
    fn from(user: User) -> Self {
        let (id, login, display_name) = user.into_parts();
        Self {
            id: id.into_uuid(),
            login: login.into_inner(),
            display_name: display_name.into_inner(),
        }
    }
}


pub struct CreateUserUseCase {
    user_repository: Arc<dyn UserRepository>
}

impl CreateUserUseCase {
    pub fn new(user_repository: Arc<dyn UserRepository>) -> Self {
        Self { user_repository }
    }

    pub async fn execute(&self, cmd: CreateUserCommand) -> UserResult<CreateUserResponse> {
        let login = Login::parse(cmd.login)?;
        let display_name = DisplayName::parse(cmd.display_name)?;

        let user = User::create(login, display_name);
        self.user_repository.save(&user).await?;

        Ok(user.into())
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::users::{MockUserRepository, SaveUserError, UserApplicationError};
    use domain::users::UserDomainError;
    use std::assert_matches;
    use std::sync::Arc;
    use uuid::Uuid;
    use crate::errors::RepositoryError;

    #[tokio::test]
    async fn creates_user_with_valid_data() {
        // Arrange
        let mut repository = MockUserRepository::new();

        repository
            .expect_save()
            .withf(|user| { user.login().as_str() == "alice" && user.display_name().as_str() == "Alice"})
            .times(1)
            .returning(|_| Ok(()));

        let use_case = CreateUserUseCase::new(
            Arc::new(repository),
        );

        let command = CreateUserCommand {
            login: "alice".into(),
            display_name: "Alice".into(),
        };

        // Act
        let response = use_case
            .execute(command)
            .await
            .expect("User creation should succeed");

        // Assert
        assert_eq!(response.login, "alice");
        assert_eq!(response.display_name, "Alice");
        assert_ne!(response.id, Uuid::nil());
    }

    #[tokio::test]
    async fn rejects_invalid_login_without_calling_repository() {
        // Arrange
        let mut repository = MockUserRepository::new();

        repository
            .expect_save()
            .never();

        let use_case = CreateUserUseCase::new(
            Arc::new(repository),
        );

        let command = CreateUserCommand {
            login: "".into(),
            display_name: "Alice".into(),
        };

        // Act
        let error = use_case
            .execute(command)
            .await
            .expect_err("User creation should fail");

        // Assert
        assert_matches!(error, UserApplicationError::Domain(UserDomainError::EmptyLogin))
    }

    #[tokio::test]
    async fn rejects_invalid_display_name_without_calling_repository() {
        // Arrange
        let mut repository = MockUserRepository::new();

        repository
            .expect_save()
            .never();

        let use_case = CreateUserUseCase::new(
            Arc::new(repository),
        );

        let command = CreateUserCommand {
            login: "alice".into(),
            display_name: "".into(),
        };

        // Act
        let result = use_case
            .execute(command)
            .await;

        // Assert
        assert_matches!(result, Err(UserApplicationError::Domain(UserDomainError::EmptyDisplayName)));
    }

    #[tokio::test]
    async fn rejects_already_existing_user() {
        // Arrange
        let mut repository = MockUserRepository::new();

        repository
            .expect_save()
            .once()
            .withf(|user| user.login().as_str() == "alice")
            .returning(|_| Err(SaveUserError::LoginAlreadyExists));

        let use_case = CreateUserUseCase::new(
            Arc::new(repository)
        );

        let command = CreateUserCommand {
            login: "alice".into(),
            display_name: "Alice".into(),
        };

        // Act
        let error = use_case
            .execute(command)
            .await
            .expect_err("User creation should fail");

        // Assert
        assert_matches!(error, UserApplicationError::LoginAlreadyExists);
    }

    #[tokio::test]
    async fn fail_when_repository_unavailable() {
        // Arrange
        let mut repository = MockUserRepository::new();

        repository
            .expect_save()
            .once()
            .returning(|_| Err(
                SaveUserError::Repository(
                    RepositoryError::Unavailable { source: "error".into() },
                ),
            ));

        let use_case = CreateUserUseCase::new(
            Arc::new(repository),
        );

        let command = CreateUserCommand {
            login: "alice".into(),
            display_name: "Alice".into(),
        };

        // Act
        let error = use_case
            .execute(command)
            .await
            .expect_err("user creation should fail");

        // Assert
        assert_matches!(
            error,
            UserApplicationError::Repository(
                RepositoryError::Unavailable { .. }
            )
        );
    }
}
