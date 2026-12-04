//! Structured error types returned by [`crate`] mobility solvers.

use tbd_protocol::{ErrorCode, ProtocolError};
use thiserror::Error;

/// Convenience result alias for mobility solver operations.
pub type Result<T> = std::result::Result<T, MobilityError>;

/// Structured mobility solver error mapped cleanly to [`ProtocolError`] at runtime boundaries.
#[derive(Debug, Error)]
pub enum MobilityError {
    /// Invalid route, objective, or force element parameters.
    #[error("{0}")]
    InvalidArguments(String),
}

impl From<MobilityError> for ProtocolError {
    fn from(err: MobilityError) -> Self {
        match err {
            MobilityError::InvalidArguments(msg) => {
                ProtocolError::new(ErrorCode::InvalidArguments, msg)
            }
        }
    }
}
