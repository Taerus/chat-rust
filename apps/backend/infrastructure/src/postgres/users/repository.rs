use crate::postgres::errors::{is_unique_violation_with_constraint, map_sqlx_error};
use crate::postgres::users::models::UserRow;
use application::errors::RepositoryError;
use application::users::{DeleteUserError, SaveUserError, UpdateUserError, UserRepository};
use async_trait::async_trait;
use domain::users::{Login, User, UserId};
use sqlx::PgPool;

const USERS_LOGIN_UNIQUE: &str = "users_login_key";

fn map_save_error(error: sqlx::Error) -> SaveUserError {
    if is_unique_violation_with_constraint(&error, USERS_LOGIN_UNIQUE) {
        return SaveUserError::LoginAlreadyExists
    }

    SaveUserError::Repository(map_sqlx_error(error))
}

fn map_update_error(error: sqlx::Error) -> UpdateUserError {
    if is_unique_violation_with_constraint(&error, USERS_LOGIN_UNIQUE) {
        return UpdateUserError::LoginAlreadyExists
    }

    UpdateUserError::Repository(map_sqlx_error(error))
}

pub struct PgUserRepository {
    pool: PgPool,
}

impl PgUserRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl UserRepository for PgUserRepository {
    async fn save(&self, user: &User) -> Result<(), SaveUserError> {
        sqlx::query!(
            r#"
            INSERT INTO public.users (id, login, display_name, created_at, updated_at)
            VALUES ($1, $2, $3, NOW(), NOW())
            "#,
            user.id().into_uuid(),
            user.login().as_str(),
            user.display_name().as_str(),
        )
            .execute(&self.pool)
            .await
            .map_err(map_save_error)?;

        Ok(())
    }

    async fn update(&self, user: &User) -> Result<(), UpdateUserError> {
        let result = sqlx::query!(
            r#"
            UPDATE public.users
            SET login = $1, display_name = $2, updated_at = NOW()
            WHERE id = $3
            "#,
            user.login().as_str(),
            user.display_name().as_str(),
            user.id().into_uuid(),
        )
            .execute(&self.pool)
            .await
            .map_err(map_update_error)?;

        if result.rows_affected() == 0 {
            return Err(UpdateUserError::NotFound);
        }

        Ok(())
    }

    async fn find_by_id(&self, id: UserId) -> Result<Option<User>, RepositoryError> {
        let row = sqlx::query_as!(
            UserRow,
            r#"
            SELECT id, login, display_name FROM public.users WHERE id = $1
            "#,
            id.into_uuid(),
        )
            .fetch_optional(&self.pool)
            .await
            .map_err(map_sqlx_error)?;

        row.map(User::try_from).transpose()
    }

    async fn find_by_login(&self, login: &Login) -> Result<Option<User>, RepositoryError> {
        let row = sqlx::query_as!(
            UserRow,
            r#"SELECT id, login, display_name FROM public.users WHERE login = $1"#,
            login.as_str()
        )
            .fetch_optional(&self.pool)
            .await
            .map_err(map_sqlx_error)?;

        row.map(User::try_from).transpose()
    }

    async fn find_all(&self) -> Result<Vec<User>, RepositoryError> {
        let rows = sqlx::query_as!(
            UserRow,
            r#"SELECT id, login, display_name FROM public.users"#,
        )
            .fetch_all(&self.pool)
            .await
            .map_err(map_sqlx_error)?;

        rows.into_iter().map(User::try_from).collect()
    }

    async fn delete(&self, id: UserId) -> Result<(), DeleteUserError> {
        let result = sqlx::query!(
            r#"DELETE FROM public.users WHERE id = $1"#,
            id.into_uuid()
        )
            .execute(&self.pool)
            .await
            .map_err(map_sqlx_error)?;

        if result.rows_affected() == 0 {
            return Err(DeleteUserError::NotFound);
        }

        Ok(())
    }
}