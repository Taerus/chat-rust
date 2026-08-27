use std::sync::Arc;
use uuid::Uuid;
use domain::users::{Login, User};
use crate::users::{UserApplicationError, UserRepository, UserResult};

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

    pub async fn execute(&self, command: GetUserByLoginQuery) -> UserResult<GetUserByLoginResponse> {
        let login = Login::parse(command.login)?;

        let user = self.user_repository
            .find_by_login(&login)
            .await?
            .ok_or(UserApplicationError::NotFound)?;

        Ok(user.into())
    }
}