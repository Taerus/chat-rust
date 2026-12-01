use std::error::Error;
use thiserror::Error;

type BoxError = Box<dyn Error + Send + Sync>;

#[derive(Debug, Error)]
pub enum RepositoryError {
    #[error("repository unavailable")]
    Unavailable {
        #[source]
        source: BoxError,
    },
    
    #[error("invalid persisted data")]
    InvalidData {
        #[source]
        source: BoxError,
    },

    #[error("unexpected repository error")]
    Unexpected {
        #[source]
        source: BoxError,
    },
}