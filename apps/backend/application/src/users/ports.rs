use crate::users::UserResult;
use async_trait::async_trait;
use domain::users::{Login, User, UserId};

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn save(&self, user: &User) -> UserResult<()>;
    async fn update(&self, user: &User) -> UserResult<()>;
    async fn find_by_id(&self, id: UserId) -> UserResult<Option<User>>;
    async fn find_by_login(&self, login: &Login) -> UserResult<Option<User>>;
    async fn find_all(&self) -> UserResult<Vec<User>>;
    async fn delete(&self, id: UserId) -> UserResult<()>;
}