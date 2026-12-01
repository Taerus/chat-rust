use sqlx::PgPool;
use uuid::Uuid;

pub async fn insert_user(
    pool: &PgPool,
    login: &str,
    display_name: &str,
) -> Result<Uuid, sqlx::Error> {
    let id = Uuid::new_v4();

    sqlx::query(
        r#"
        INSERT INTO users (id, login, display_name)
        VALUES ($1, $2, $3)
        "#,
    )
        .bind(id)
        .bind(login)
        .bind(display_name)
        .execute(pool)
        .await?;

    Ok(id)
}


pub async fn insert_user_identity(
    pool: &PgPool,
    user_id: Uuid,
    issuer: &str,
    subject: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO user_identities (id, user_id, issuer, subject)
        VALUES ($1, $2, $3, $4)
        "#,
    )
        .bind(Uuid::new_v4())
        .bind(user_id)
        .bind(issuer)
        .bind(subject)
        .execute(pool)
        .await?;

    Ok(())
}