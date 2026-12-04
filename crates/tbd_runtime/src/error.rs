//! Structured error types returned by [`crate`] runtime operations.

use tbd_protocol::{ErrorCode, ProtocolError};
use thiserror::Error;

/// Convenience result alias for runtime operations.
pub type Result<T> = std::result::Result<T, RuntimeError>;

/// Structured runtime error convertible into [`ProtocolError`].
#[derive(Debug, Error)]
pub enum RuntimeError {
    /// Wire/protocol error forwarded from a subsystem or domain crate.
    #[error("{0}")]
    Protocol(#[from] ProtocolError),
    /// Loopback HTTP or transport failure.
    #[error("{0}")]
    Transport(String),
}

impl From<RuntimeError> for ProtocolError {
    fn from(err: RuntimeError) -> Self {
        match err {
            RuntimeError::Protocol(p) => p,
            RuntimeError::Transport(msg) => ProtocolError::new(ErrorCode::InternalError, msg),
        }
    }
}
