//! Structured error types returned by [`crate`] terrain decoders and analyzers.

use tbd_protocol::{ErrorCode, ProtocolError};
use thiserror::Error;

/// Convenience result alias for terrain engine operations.
pub type Result<T> = std::result::Result<T, TerrainError>;

/// Structured terrain error mapped cleanly to [`ProtocolError`] at runtime boundaries.
#[derive(Debug, Error)]
pub enum TerrainError {
    /// Invalid request parameter or unsupported binary format.
    #[error("{0}")]
    InvalidInput(String),
    /// Requested terrain file or archive entry was not found.
    #[error("{0}")]
    NotFound(String),
    /// Filesystem read error while opening an offline `.wrp` or `.pbo` file.
    #[error("{0}")]
    Io(String),
}

impl From<TerrainError> for ProtocolError {
    fn from(err: TerrainError) -> Self {
        match err {
            TerrainError::InvalidInput(msg) => ProtocolError::new(ErrorCode::InvalidArguments, msg),
            TerrainError::NotFound(msg) => ProtocolError::new(ErrorCode::NotFound, msg),
            TerrainError::Io(msg) => ProtocolError::new(ErrorCode::InternalError, msg),
        }
    }
}
