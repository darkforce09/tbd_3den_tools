//! Structured wire-level error type returned across subsystem boundaries.

use crate::wire::ErrorCode;
use thiserror::Error;

/// Domain error serialized into a failed [`crate::wire::ResponseEnvelope`].
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{code:?}: {message}")]
pub struct ProtocolError {
    /// Machine-readable error category.
    pub code: ErrorCode,
    /// Human-readable diagnostic message.
    pub message: String,
}

impl ProtocolError {
    /// Constructs a new [`ProtocolError`].
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}
