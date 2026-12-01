use sqlx::Error;
use application::errors::RepositoryError;

pub fn is_unique_violation(err: &Error) -> bool {
    err.as_database_error()
        .is_some_and(|db_err| db_err.is_unique_violation())
}

pub fn is_unique_violation_with_constraint(err: &Error, constraint: &str) -> bool {
    err.as_database_error().is_some_and(|db_err| {
            db_err.is_unique_violation() && db_err.constraint() == Some(constraint)
    })
}

pub fn is_foreign_key_violation(err: &Error) -> bool {
    err.as_database_error()
        .is_some_and(|db_err| db_err.is_foreign_key_violation())
}

pub fn map_sqlx_error(error: Error) -> RepositoryError {
    match error {
        Error::PoolTimedOut | Error::PoolClosed =>
            RepositoryError::Unavailable {
                source: Box::new(error)
            },
        
        _ =>
            RepositoryError::Unexpected {
                source: Box::new(error)
            },
    }
}