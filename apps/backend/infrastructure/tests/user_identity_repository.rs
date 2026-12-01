pub mod common;

use application::identity::ports::UserIdentityRepository;
use domain::users::UserId;
use infrastructure::postgres::auth::repository::PgUserIdentityRepository;
use sqlx::PgPool;
use crate::common::{insert_user, insert_user_identity};

#[sqlx::test(migrations = "../migrations")]
async fn find_user_id_returns_existing_user(
    pool: PgPool,
) -> Result<(), Box<dyn std::error::Error>> {
    // Arrange
    let issuer = "https://identity.exemple.com";
    let subject = "external-user-123";

    let user_id = insert_user(&pool, "test-user", "User").await?;
    insert_user_identity(&pool, user_id, issuer, subject).await?;

    let repository = PgUserIdentityRepository::new(pool);

    // Act
    let result = repository
        .find_user_id(issuer, subject)
        .await
        .expect("Identity resolution should succeed");

    // Assert
    assert_eq!(
        result.map(UserId::into_uuid),
        Some(user_id)
    );

    Ok(())
}


#[sqlx::test(migrations = "../migrations")]
async fn find_user_id_returns_none_when_identity_unknown(
    pool: PgPool,
) {
    // Arrange
    let repository = PgUserIdentityRepository::new(pool);

    // Act
    let result = repository.find_user_id(
        "https://identity.exemple.com",
        "unknown-subject",
    )
        .await
        .expect("Repository query should succeed");

    // Assert
    assert!(result.is_none())
}


#[sqlx::test(migrations = "../migrations")]
async fn find_user_id_differentiates_users_with_same_subject_but_different_issuers(
    pool: PgPool,
) -> Result<(), Box<dyn std::error::Error>> {
    // Arrange
    let issuer_a = "https://provider-a.example.com";
    let issuer_b = "https://provider-b.example.com";
    let subject = "123456";

    let user_a_id = insert_user(&pool, "user-a", "User A").await?;
    let user_b_id = insert_user(&pool, "user-b", "User B").await?;

    insert_user_identity(&pool, user_a_id, issuer_a, subject).await?;
    insert_user_identity(&pool, user_b_id, issuer_b, subject).await?;

    let repository = PgUserIdentityRepository::new(pool);

    // Act
    let result_a = repository.find_user_id(issuer_a, subject).await?;
    let result_b = repository.find_user_id(issuer_b, subject).await?;

    // Assert
    assert_eq!(
        result_a.map(UserId::into_uuid),
        Some(user_a_id)
    );
    assert_eq!(
        result_b.map(UserId::into_uuid),
        Some(user_b_id)
    );

    Ok(())
}

#[sqlx::test(migrations = "../migrations")]
async fn find_user_id_differentiates_users_with_same_issuer_but_different_subjects(
    pool: PgPool,
) -> Result<(), Box<dyn std::error::Error>> {
    // Arrange
    let issuer = "https://provider.example.com";
    let subject_a = "external-user-a";
    let subject_b = "external-user-b";

    let user_a_id = insert_user(&pool, "user-a", "User A").await?;
    let user_b_id = insert_user(&pool, "user-b", "User B").await?;

    insert_user_identity(&pool, user_a_id, issuer, subject_a).await?;
    insert_user_identity(&pool, user_b_id, issuer, subject_b).await?;

    let repository = PgUserIdentityRepository::new(pool);

    // Act
    let result_a = repository.find_user_id(issuer, subject_a).await?;
    let result_b = repository.find_user_id(issuer, subject_b).await?;

    // Assert
    assert_eq!(
        result_a.map(UserId::into_uuid),
        Some(user_a_id)
    );
    assert_eq!(
        result_b.map(UserId::into_uuid),
        Some(user_b_id)
    );

    Ok(())
}