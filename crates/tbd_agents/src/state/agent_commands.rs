//! Internal commands sent from [`crate::runtime::AgentHostHandle`] into warm ACP provider hubs.

use serde_json::Value;
use std::path::PathBuf;

/// Structured response supplied for a pending ACP elicitation prompt.
#[derive(Debug, Clone)]
pub enum ElicitationResponsePayload {
    /// Accept with structured form field values.
    Accept(Value),
    /// Explicitly decline the request.
    Decline,
    /// Cancel without answering.
    Cancel,
}

/// Asynchronous command dispatched into a persistent per-provider ACP hub loop.
#[derive(Debug, Clone)]
pub enum HubCommand {
    /// Query `session/list` on the connected ACP provider.
    ListRemoteSessions {
        /// Optional working directory filter passed to `ListSessionsRequest::cwd`.
        cwd: Option<PathBuf>,
    },
    /// Open a new ACP session (`session/new`).
    StartSession {
        /// Runtime-assigned live session ID.
        live_session_id: u32,
        /// Working directory for the new session.
        cwd: PathBuf,
        /// Whether to inject `tbd_3den_tools` MCP server into `mcp_servers`.
        auto_wire_mcp: bool,
    },
    /// Load or resume an existing ACP session (`session/load` or `session/resume`).
    ResumeSession {
        /// Runtime-assigned live session ID.
        live_session_id: u32,
        /// Provider-native ACP session ID to resume.
        acp_session_id: String,
        /// Working directory for the resumed session.
        cwd: PathBuf,
        /// Whether to inject `tbd_3den_tools` MCP server into `mcp_servers`.
        auto_wire_mcp: bool,
    },
    /// Fork an existing live ACP session (`session/fork`).
    ForkSession {
        /// Runtime-assigned live session ID for the forked child.
        new_live_session_id: u32,
        /// Source live session ID to fork from.
        source_live_session_id: u32,
        /// Optional ACP turn cursor ID to fork at.
        cursor_id: Option<String>,
    },
    /// Send or queue a prompt turn (`session/prompt`).
    SendPrompt {
        /// Target live session ID.
        live_session_id: u32,
        /// Prompt text.
        prompt: String,
    },
    /// Cancel the active turn (`session/cancel`).
    CancelTurn {
        /// Target live session ID.
        live_session_id: u32,
    },
    /// Change active session mode (`session/set_mode`).
    SetMode {
        /// Target live session ID.
        live_session_id: u32,
        /// Mode identifier.
        mode_id: String,
    },
    /// Update a typed session config option (`session/set_config_option`).
    SetConfigOption {
        /// Target live session ID.
        live_session_id: u32,
        /// Config option identifier.
        config_id: String,
        /// Target JSON value (string or boolean).
        value: Value,
    },
    /// Answer a pending permission request.
    AnswerPermission {
        /// Target live session ID.
        live_session_id: u32,
        /// Chosen `option_id`, or `None` to cancel.
        option_id: Option<String>,
    },
    /// Answer a pending elicitation request.
    AnswerElicitation {
        /// Target live session ID.
        live_session_id: u32,
        /// Structured response payload.
        response: ElicitationResponsePayload,
    },
    /// Close and detach one live session (`session/close`).
    StopSession {
        /// Target live session ID.
        live_session_id: u32,
    },
    /// Gracefully shut down the provider hub connection.
    Shutdown,
}
