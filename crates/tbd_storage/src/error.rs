//! Structured error types returned by [`crate`] storage stores.

use tbd_protocol::{ErrorCode, ProtocolError};
use thiserror::Error;

/// Convenience result alias for storage operations.
pub type Result<T> = std::result::Result<T, StorageError>;

/// Structured persistence error mapped cleanly to [`ProtocolError`] at runtime boundaries.
#[derive(Debug, Error)]
pub enum StorageError {
    /// Composition path failed normalization or safety validation.
    #[error("{0}")]
    InvalidPath(String),
    /// Requested composition or record does not exist.
    #[error("{0}")]
    NotFound(String),
    /// Write operation would exceed the configured database byte quota.
    #[error("{0}")]
    QuotaExceeded(String),
    /// Filesystem or SQLite I/O error.
    #[error("{0}")]
    Database(String),
    /// JSON serialization or deserialization failure for a cached record.
    #[error("storage serialization error: {0}")]
    Serialization(String),
}

impl From<rusqlite::Error> for StorageError {
    fn from(err: rusqlite::Error) -> Self {
        Self::Database(err.to_string())
    }
}

impl From<serde_json::Error> for StorageError {
    fn from(err: serde_json::Error) -> Self {
        Self::Serialization(err.to_string())
    }
}

impl From<StorageError> for ProtocolError {
    fn from(err: StorageError) -> Self {
        match err {
            StorageError::InvalidPath(msg) => ProtocolError::new(ErrorCode::InvalidPath, msg),
            StorageError::NotFound(msg) => ProtocolError::new(ErrorCode::NotFound, msg),
            StorageError::QuotaExceeded(msg) => ProtocolError::new(ErrorCode::QuotaExceeded, msg),
            StorageError::Database(msg) => ProtocolError::new(ErrorCode::DatabaseError, msg),
            StorageError::Serialization(msg) => ProtocolError::new(ErrorCode::InternalError, msg),
        }
    }
}
