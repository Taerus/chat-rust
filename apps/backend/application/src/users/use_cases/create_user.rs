use crate::users::{UserApplicationError, UserRepository, UserResult};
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

        if self.user_repository.find_by_login(&login).await?.is_some() {
            return Err(UserApplicationError::AlreadyExists);
        }

        let user = User::create(login, display_name);
        self.user_repository.save(&user).await?;

        Ok(user.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use domain::users::UserDomainError;
    use std::sync::Mutex;

    #[derive(Default)]
    struct MockUserRepository {
        existing_user: Option<User>,
        find_error: Option<UserApplicationError>,
        save_error: Option<UserApplicationError>,
        saved_users: Mutex<Vec<User>>,
    }

    #[async_trait]
    impl UserRepository for MockUserRepository {
        async fn save(&self, user: &User) -> UserResult<()> {
            if let Some(err) = &self.save_error {
                return Err(err.clone());
            }

            self.saved_users.lock().unwrap().push(user.clone());

            Ok(())
        }

        async fn update(&self, _user: &User) -> UserResult<()> {
            unimplemented!("not used by CreateUserUseCase")
        }

        async fn find_by_id(&self, _id: domain::users::UserId) -> UserResult<Option<User>> {
            unimplemented!("not used by CreateUserUseCase")
        }

        async fn find_by_login(&self, _login: &Login) -> UserResult<Option<User>> {
            if let Some(err) = &self.find_error {
                return Err(err.clone());
            }

            Ok(self.existing_user.clone())
        }

        async fn find_all(&self) -> UserResult<Vec<User>> {
            unimplemented!("not used by CreateUserUseCase")
        }

        async fn delete(&self, _id: domain::users::UserId) -> UserResult<()> {
            unimplemented!("not used by CreateUserUseCase")
        }
    }

    fn command(login: &str, display_name: &str) -> CreateUserCommand {
        CreateUserCommand {
            login: login.to_string(),
            display_name: display_name.to_string(),
        }
    }

    #[tokio::test]
    async fn should_create_user_when_login_and_display_name_are_valid() {
        let repository = Arc::new(MockUserRepository::default());
        let use_case = CreateUserUseCase::new(repository.clone());

        let response = use_case
            .execute(command("jdoe", "John Doe"))
            .await
            .expect("user creation should succeed");

        assert_eq!(response.login, "jdoe");
        assert_eq!(response.display_name, "John Doe");
        assert_eq!(repository.saved_users.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn should_fail_when_login_is_empty() {
        let repository = Arc::new(MockUserRepository::default());
        let use_case = CreateUserUseCase::new(repository.clone());

        let error = use_case
            .execute(command("", "John Doe"))
            .await
            .unwrap_err();

        assert_eq!(error, UserApplicationError::Domain(UserDomainError::EmptyLogin));
        assert!(repository.saved_users.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn should_fail_when_display_name_is_invalid() {
        let repository = Arc::new(MockUserRepository::default());
        let use_case = CreateUserUseCase::new(repository.clone());

        let error = use_case
            .execute(command("jdoe", ""))
            .await
            .unwrap_err();

        assert_eq!(error, UserApplicationError::Domain(UserDomainError::EmptyDisplayName));
        assert!(repository.saved_users.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn should_fail_when_login_is_already_taken() {
        let existing_user = User::create(
            Login::parse("jdoe").unwrap(),
            DisplayName::parse("Existing John").unwrap(),
        );
        let repository = Arc::new(MockUserRepository {
            existing_user: Some(existing_user),
            ..Default::default()
        });
        let use_case = CreateUserUseCase::new(repository.clone());

        let error = use_case
            .execute(command("jdoe", "John Doe"))
            .await
            .unwrap_err();

        assert_eq!(error, UserApplicationError::AlreadyExists);
        assert!(repository.saved_users.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn should_propagate_error_when_find_by_login_fails() {
        let repository = Arc::new(MockUserRepository {
            find_error: Some(UserApplicationError::NotFound),
            ..Default::default()
        });
        let use_case = CreateUserUseCase::new(repository.clone());

        let error = use_case
            .execute(command("jdoe", "John Doe"))
            .await
            .unwrap_err();

        assert_eq!(error, UserApplicationError::NotFound);
    }

    #[tokio::test]
    async fn should_propagate_error_when_save_fails() {
        let repository = Arc::new(MockUserRepository {
            save_error: Some(UserApplicationError::AlreadyExists),
            ..Default::default()
        });
        let use_case = CreateUserUseCase::new(repository.clone());

        let error = use_case
            .execute(command("jdoe", "John Doe"))
            .await
            .unwrap_err();

        assert_eq!(error, UserApplicationError::AlreadyExists);
    }
}
