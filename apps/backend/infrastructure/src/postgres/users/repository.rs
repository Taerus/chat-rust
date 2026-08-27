use crate::postgres::users::models::UserRow;
use application::users::{UserApplicationError, UserRepository, UserResult};
use async_trait::async_trait;
use domain::users::{Login, User, UserId};
use sqlx::PgPool;

pub struct PgUserRepository {
    pool: PgPool,
}

impl PgUserRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn map_sqlx_error(err: sqlx::Error) -> UserApplicationError {
    if let sqlx::Error::Database(ref db_err) = err
        && db_err.code().as_deref() == Some("23505")
    {
        return UserApplicationError::AlreadyExists;
    }

    UserApplicationError::Infrastructure(err.to_string())
}

#[async_trait]
impl UserRepository for PgUserRepository {
    async fn save(&self, user: &User) -> UserResult<()> {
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
            .map_err(map_sqlx_error)?;

        Ok(())
    }

    async fn update(&self, user: &User) -> UserResult<()> {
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
            .map_err(map_sqlx_error)?;

        if result.rows_affected() == 0 {
            return Err(UserApplicationError::NotFound);
        }

        Ok(())
    }

    async fn find_by_id(&self, id: UserId) -> UserResult<Option<User>> {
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

    async fn find_by_login(&self, login: &Login) -> UserResult<Option<User>> {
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

    async fn find_all(&self) -> UserResult<Vec<User>> {
        let rows = sqlx::query_as!(
            UserRow,
            r#"SELECT id, login, display_name FROM public.users"#,
        )
            .fetch_all(&self.pool)
            .await
            .map_err(map_sqlx_error)?;

        rows.into_iter().map(User::try_from).collect()
    }

    async fn delete(&self, id: UserId) -> UserResult<()> {
        let result = sqlx::query!(
            r#"DELETE FROM public.users WHERE id = $1"#,
            id.into_uuid()
        )
            .execute(&self.pool)
            .await
            .map_err(map_sqlx_error)?;

        if result.rows_affected() == 0 {
            return Err(UserApplicationError::NotFound);
        }

        Ok(())
    }
}