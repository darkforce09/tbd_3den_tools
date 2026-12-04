//! Structured error types returned by `tbd_mcp` CLI argument parsing and loopback transport.

use thiserror::Error;

/// Convenience result alias for `tbd_mcp` operations.
pub(crate) type Result<T> = std::result::Result<T, McpCliError>;

/// Structured CLI and loopback transport error.
#[derive(Debug, Error)]
pub(crate) enum McpCliError {
    /// Invalid CLI flag, argument, or JSON payload.
    #[error("{0}")]
    InvalidArgs(String),
    /// Loopback HTTP connection, framing, or JSON parse failure.
    #[error("{0}")]
    Transport(String),
}
