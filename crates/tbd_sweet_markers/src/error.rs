//! Structured error types returned by [`crate`] Sweet Markers compilation.

use tbd_protocol::{ErrorCode, ProtocolError};
use thiserror::Error;

/// Convenience result alias for Sweet Markers operations.
pub type Result<T> = std::result::Result<T, SweetMarkersError>;

/// Structured compiler error mapped to [`ProtocolError`] at runtime boundaries.
#[derive(Debug, Error)]
pub enum SweetMarkersError {
    /// Compiled clipboard payload violated the semicolon-free invariant required by `swt_markers_a3`.
    #[error("compiled SWT string violated semicolon invariant")]
    SemicolonInvariantViolated,
}

impl From<SweetMarkersError> for ProtocolError {
    fn from(err: SweetMarkersError) -> Self {
        match err {
            SweetMarkersError::SemicolonInvariantViolated => {
                ProtocolError::new(ErrorCode::InternalError, err.to_string())
            }
        }
    }
}
