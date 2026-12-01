use application::errors::RepositoryError;
use domain::users::{DisplayName, Login, User, UserId};
use sqlx::FromRow;
use std::error::Error;
use uuid::Uuid;

#[derive(Debug, FromRow)]
pub(super) struct UserRow {
    pub id: Uuid,
    pub login: String,
    pub display_name: String,
}

impl TryFrom<UserRow> for User {
    type Error = RepositoryError;

    fn try_from(row: UserRow) -> Result<Self, Self::Error> {
        let login = Login::try_from(row.login)
            .map_err(invalid_data)?;

        let display_name = DisplayName::try_from(row.display_name)
            .map_err(invalid_data)?;

        Ok(User::restore(
            UserId::from_uuid(row.id),
            login,
            display_name,
        ))
    }
}

fn invalid_data(
    error: impl Error + Send + Sync + 'static,
) -> RepositoryError {
    RepositoryError::InvalidData {
        source: Box::new(error),
    }
}