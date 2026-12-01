pub mod common;

use crate::common::{insert_user, insert_user_identity};
use infrastructure::postgres::errors::{is_foreign_key_violation, is_unique_violation};
use sqlx::PgPool;
use uuid::Uuid;

#[sqlx::test(migrations = "../migrations")]
async fn cannot_assign_same_identity_to_multiple_users(
    pool: PgPool,
) -> Result<(), Box<dyn std::error::Error>> {
    // Arrange
    let user_a_id = insert_user(&pool, "user-a", "User A").await?;
    let user_b_id = insert_user(&pool, "user-b", "User B").await?;

    let issuer = "https://provider.example.com";
    let subject = "external-user-123";

    insert_user_identity(&pool, user_a_id, issuer, subject).await?;

    // Act
    let result = insert_user_identity(&pool, user_b_id, issuer, subject).await;

    // Assert
    let error = result.expect_err("The same external identity cannot be assigned twice");

    assert!(is_unique_violation(&error));

    Ok(())
}


#[sqlx::test(migrations = "../migrations")]
async fn cannot_create_identity_for_unknown_user(
    pool: PgPool,
) -> Result<(), Box<dyn std::error::Error>> {
    // Arrange
    let unknown_user_id = Uuid::new_v4();

    // Act
    let result = insert_user_identity(
        &pool,
        unknown_user_id,
        "https://provider.example.com",
        "external-user-123",
    ).await;

    // Assert
    let error = result.expect_err("An identity must reference an existing user");

    assert!(is_foreign_key_violation(&error));

    Ok(())
}


#[sqlx::test(migrations = "../migrations")]
async fn deleting_user_removes_its_identities(
    pool: PgPool,
) -> Result<(), Box<dyn std::error::Error>> {
    // Arrange
    let user_id = insert_user(&pool, "user", "User").await?;
    let issuer = "https://provider.example.com";
    let subject =  "external-user-123";

    insert_user_identity(&pool, user_id, issuer, subject).await?;

    //Act
    sqlx::query("DELETE  FROM users WHERE id = $1")
        .bind(user_id)
        .execute(&pool)
        .await?;

    // Assert
    let remaining_identities: i64 = sqlx::query_scalar(
        r#"
        SELECT count(*)
        FROM user_identities
        WHERE user_id = $1
        "#
    )
        .bind(user_id)
        .fetch_one(&pool)
        .await?;

    assert_eq!(remaining_identities, 0);

    Ok(())
}