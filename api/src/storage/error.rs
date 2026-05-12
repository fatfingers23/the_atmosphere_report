use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("fjall: {0}")]
    Fjall(#[from] fjall::Error),
    #[error("postcard: {0}")]
    Postcard(#[from] postcard::Error),
    #[error("corrupt key {key}: {reason}")]
    Corrupt { key: String, reason: &'static str },
}

pub type StorageResult<T> = Result<T, StorageError>;
