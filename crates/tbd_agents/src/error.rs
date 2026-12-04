//! Structured error types returned by [`crate`] ACP host and session discovery operations.

use tbd_protocol::{ErrorCode, ProtocolError};
use thiserror::Error;

/// Convenience result alias for agent host operations.
pub type Result<T> = std::result::Result<T, AgentError>;

/// Structured agent subsystem error mapped cleanly to [`ProtocolError`] at runtime boundaries.
#[derive(Debug, Error)]
pub enum AgentError {
    /// Unknown or unsupported provider key.
    #[error("unknown agent provider '{0}'")]
    UnknownProvider(String),
    /// Requested live session ID does not exist.
    #[error("live agent session {0} not found")]
    SessionNotFound(u32),
    /// Requested discovered session or transcript was not found on disk.
    #[error("discovered session '{session_id}' for provider '{provider}' not found")]
    DiscoveredSessionNotFound {
        /// Provider key.
        provider: String,
        /// Provider-native session identifier.
        session_id: String,
    },
    /// Invalid request arguments (e.g. empty prompt, unknown elicitation action).
    #[error("{0}")]
    InvalidArguments(String),
    /// Provider executable is missing or command failed to parse.
    #[error("{0}")]
    ProviderUnavailable(String),
    /// Internal runtime, channel, or I/O failure.
    #[error("{0}")]
    Internal(String),
}

impl From<AgentError> for ProtocolError {
    fn from(err: AgentError) -> Self {
        match err {
            AgentError::UnknownProvider(_) | AgentError::InvalidArguments(_) => {
                ProtocolError::new(ErrorCode::InvalidArguments, err.to_string())
            }
            AgentError::SessionNotFound(_) | AgentError::DiscoveredSessionNotFound { .. } => {
                ProtocolError::new(ErrorCode::NotFound, err.to_string())
            }
            AgentError::ProviderUnavailable(_) => {
                ProtocolError::new(ErrorCode::SubsystemUnavailable, err.to_string())
            }
            AgentError::Internal(_) => {
                ProtocolError::new(ErrorCode::InternalError, err.to_string())
            }
        }
    }
}
