pub mod common;

use crate::common::insert_user;
use application::errors::RepositoryError;
use application::users::{SaveUserError, UpdateUserError, UserRepository};
use domain::users::{Login, User, UserId};
use infrastructure::postgres::users::repository::PgUserRepository;
use sqlx::{PgPool, Row};
use std::assert_matches;
use uuid::Uuid;

fn make_user(login: &str, display_name: &str) -> User {
    User::create(
        login.try_into().expect("invalid user login"),
        display_name.try_into().expect("invalid user display_name"),
    )
}


#[sqlx::test(migrations = "../migrations")]
async fn save_persists_user(
    pool: PgPool,
) -> Result<(), Box<dyn std::error::Error>> {
    // Arrange
    let user = make_user("alice", "Alice");
    let expected_id = user.id().into_uuid();

    let repository = PgUserRepository::new(pool.clone());

    // Act
    repository
        .save(&user)
        .await
        .expect("Save should success.");

    let row = sqlx::query(
        r#"
        SELECT id, login, display_name
        FROM public.users
        WHERE id = $1
        "#,
    )
        .bind(expected_id)
        .fetch_one(&pool)
        .await?;

    // Assert
    assert_eq!(row.try_get::<Uuid, _>("id")?, expected_id);
    assert_eq!(row.try_get::<String, _>("login")?, "alice");
    assert_eq!(row.try_get::<String, _>("display_name")?, "Alice");

    Ok(())
}

#[sqlx::test(migrations = "../migrations")]
async fn save_returns_already_exists_when_login_is_taken(
    pool: PgPool,
) -> Result<(), Box<dyn std::error::Error>> {
    // Arrange
    let user_a = make_user("alice", "Alice A");
    let user_b = make_user("alice", "Alice B");

    let repository = PgUserRepository::new(pool.clone());

    repository.save(&user_a).await?;

    // Act
    let result = repository.save(&user_b).await;

    // Assert
    assert_matches!(result, Err(SaveUserError::LoginAlreadyExists));

    Ok(())
}

#[sqlx::test(migrations = "../migrations")]
async fn update_persists_user_modifications(
    pool: PgPool,
) -> Result<(), Box<dyn std::error::Error>> {
    // Arrange
    let id = insert_user(&pool, "alice", "Alice").await?;

    let user = User::restore(
        UserId::from_uuid(id),
        "alicemodified".try_into()?,
        "Alice modified".try_into()?,
    );

    let repository = PgUserRepository::new(pool.clone());

    // Act
    repository.update(&user).await?;

    // Assert
    let row = sqlx::query(
        "SELECT login, display_name FROM public.users WHERE id = $1"
    )
        .bind(id)
        .fetch_one(&pool)
        .await?;

    assert_eq!(row.try_get::<String, _>("login")?, "alicemodified");
    assert_eq!(row.try_get::<String, _>("display_name")?, "Alice modified");

    Ok(())
}

#[sqlx::test(migrations = "../migrations")]
async fn update_returns_not_found_when_user_does_not_exist(
    pool: PgPool,
) -> Result<(), Box<dyn std::error::Error>> {
    // Arrange
    let user = make_user("alice", "Alice");

    let repository = PgUserRepository::new(pool.clone());

    // Act
    let result = repository.update(&user).await;

    // Assert
    assert_matches!(result, Err(UpdateUserError::NotFound));

    Ok(())
}

#[sqlx::test(migrations = "../migrations")]
async fn update_returns_already_exists_when_login_is_taken(
    pool: PgPool,
) -> Result<(), Box<dyn std::error::Error>> {
    // Arrange
    insert_user(&pool, "alice", "Alice").await?;
    let bob_id = insert_user(&pool, "bob", "Bob").await?;

    let user = User::restore(
        UserId::from_uuid(bob_id),
        "alice".try_into()?,
        "Bob".try_into()?,
    );

    let repository = PgUserRepository::new(pool.clone());

    // Act
    let result = repository.update(&user).await;

    // Assert
    assert_matches!(result, Err(UpdateUserError::LoginAlreadyExists));

    Ok(())
}

#[sqlx::test(migrations = "../migrations")]
async fn find_by_id_return_user(
    pool: PgPool,
) -> Result<(), Box<dyn std::error::Error>> {
    // Arrange
    let repository = PgUserRepository::new(pool.clone());

    let id = insert_user(&pool, "alice", "Alice").await?;

    // Act
    let result = repository.find_by_id(UserId::from_uuid(id)).await?;

    // Assert
    let found = result.expect("User should exist");
    assert_eq!(found.id().into_uuid(), id);
    assert_eq!(found.login().as_str(), "alice");

    Ok(())
}

#[sqlx::test(migrations = "../migrations")]
async fn find_by_id_return_none_when_user_does_not_exist(
    pool: PgPool,
) -> Result<(), Box<dyn std::error::Error>> {
    // Arrange
    let repository = PgUserRepository::new(pool.clone());
    let unknown_id = UserId::new();

    // Act
    let result = repository.find_by_id(unknown_id).await?;

    // Assert
    assert!(result.is_none());

    Ok(())
}

#[sqlx::test(migrations = "../migrations")]
async fn find_by_id_return_invalid_data_when_user_cannot_be_restored(
    pool: PgPool,
) -> Result<(), Box<dyn std::error::Error>> {
    // Arrange
    let id = insert_user(&pool, "", "Alice").await?;

    let repository = PgUserRepository::new(pool.clone());

    // Act
    let result = repository.find_by_id(UserId::from_uuid(id)).await;

    // Assert
    assert_matches!(result, Err(RepositoryError::InvalidData { .. }));

    Ok(())
}

#[sqlx::test(migrations = "../migrations")]
async fn find_by_login_return_user(
    pool: PgPool,
) -> Result<(), Box<dyn std::error::Error>> {
    // Arrange
    let repository = PgUserRepository::new(pool.clone());

    let id = insert_user(&pool, "alice", "Alice").await?;
    let login = Login::parse("alice")?;

    // Act
    let result = repository.find_by_login(&login).await?;

    // Assert
    let found = result.expect("User should exist");
    assert_eq!(found.id().into_uuid(), id);
    assert_eq!(found.login().as_str(), "alice");

    Ok(())
}

#[sqlx::test(migrations = "../migrations")]
async fn find_by_login_return_none_when_user_does_not_exist(
    pool: PgPool,
) -> Result<(), Box<dyn std::error::Error>> {
    // Arrange
    let login = Login::parse("alice")?;

    let repository = PgUserRepository::new(pool.clone());

    // Act
    let result = repository.find_by_login(&login).await?;

    // Assert
    assert!(result.is_none());

    Ok(())
}

#[sqlx::test(migrations = "../migrations")]
async fn find_by_login_return_invalid_data_when_user_cannot_be_restored(
    pool: PgPool,
) -> Result<(), Box<dyn std::error::Error>> {
    // Arrange
    insert_user(&pool, "alice", "").await?;

    let login = Login::parse("alice")?;

    let repository = PgUserRepository::new(pool.clone());

    // Act
    let result = repository.find_by_login(&login).await;

    // Assert
    assert_matches!(result, Err(RepositoryError::InvalidData { .. }));

    Ok(())
}

// TODO tests for find_all and delete