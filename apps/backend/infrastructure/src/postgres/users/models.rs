use application::users::UserApplicationError;
use domain::users::{User, UserId};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, FromRow)]
pub(super) struct UserRow {
    pub id: Uuid,
    pub login: String,
    pub display_name: String,
}

impl TryFrom<UserRow> for User {
    type Error = UserApplicationError;

    fn try_from(row: UserRow) -> Result<Self, Self::Error> {
        let login = row.login.try_into()?;
        let display_name = row.display_name.try_into()?;

        Ok(User::restore(UserId::from_uuid(row.id), login, display_name))
    }
}