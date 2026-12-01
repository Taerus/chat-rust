use sqlx::PgPool;

pub mod users;
pub mod auth;
pub mod errors;

pub async fn init_db_pool(database_url: &str) -> Result<PgPool, sqlx::Error> {
    let pool = PgPool::connect(database_url).await?;

    sqlx::migrate!("../migrations")
        .run(&pool)
        .await?;

    Ok(pool)
}