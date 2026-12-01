use application::errors::RepositoryError;
use application::identity::ports::UserIdentityRepository;
use async_trait::async_trait;
use domain::users::UserId;
use sqlx::PgPool;

pub struct PgUserIdentityRepository {
    pool: PgPool,
}

impl PgUserIdentityRepository {
    pub fn new(pg_pool: PgPool) -> Self {
        Self { pool: pg_pool }
    } 
}

#[async_trait]
impl UserIdentityRepository for PgUserIdentityRepository {
    async fn find_user_id(&self, issuer: &str, subject: &str)-> Result<Option<UserId>, RepositoryError> {
        let user_id = sqlx::query_scalar!(
            r#"
            SELECT user_id
            FROM public.user_identities
            WHERE issuer = $1
              AND subject = $2
            "#,
            issuer,
            subject,
        )
            .fetch_optional(&self.pool)
            .await
            .map_err(map_sqlx_error)?
            .map(UserId::from_uuid);

        Ok(user_id)
    }
}

fn map_sqlx_error(error: sqlx::Error) -> RepositoryError {
    match error {
        sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed =>
            RepositoryError::Unavailable {
                source: Box::new(error),
            },
        _ => RepositoryError::Unexpected {
                source: Box::new(error),
            },
    }
}