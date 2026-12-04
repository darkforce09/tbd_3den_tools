//! Live ACP session status, interactive permission/elicitation prompts, and event stream DTOs.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Lifecycle state of an active ACP session hosted by `tbd_agents`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AgentSessionStatusDto {
    /// Provider hub is starting or loading the session.
    Starting,
    /// Connected and idle, waiting for the next prompt.
    Ready,
    /// Actively executing a prompt turn.
    Busy,
    /// Waiting on a permission or elicitation response from the user.
    WaitingForUser,
    /// Session ended or disconnected.
    Ended,
}

/// Interactive permission option presented by an ACP agent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PermissionOptionDto {
    /// Option identifier echoed back in `agents.respond_permission`.
    pub option_id: String,
    /// Display label (for example `"Allow once"`, `"Allow always"`, `"Reject"`).
    pub label: String,
    /// Semantic kind (`"allow_once"`, `"allow_always"`, `"reject_once"`, `"reject_always"`).
    pub kind: String,
}

/// Pending ACP permission request requiring user approval.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PermissionPromptDto {
    /// Live session ID awaiting approval.
    pub live_session_id: u32,
    /// Summary of the action the agent is asking to perform.
    pub title: String,
    /// Available choices to send back via `agents.respond_permission`.
    pub options: Vec<PermissionOptionDto>,
}

/// Snapshot of one live ACP session hosted inside `tbd_agents`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LiveSessionSummaryDto {
    /// Runtime-assigned live session identifier.
    pub live_session_id: u32,
    /// Provider key (`"claude"`, `"antigravity"`, `"codex"`, etc.).
    pub provider: String,
    /// Provider-native ACP session ID once negotiated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acp_session_id: Option<String>,
    /// Working directory bound to this live session.
    pub cwd: String,
    /// Current session lifecycle status.
    pub status: AgentSessionStatusDto,
    /// Active agent mode ID (e.g. `"plan"`, `"code"`), if reported.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_mode: Option<String>,
    /// Available mode IDs reported by the provider.
    #[serde(default)]
    pub available_modes: Vec<String>,
    /// Pending permission prompt, if waiting on user confirmation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending_permission: Option<PermissionPromptDto>,
}

/// Monotonically sequenced live agent event emitted over `agents.poll_events` / `ExtensionCallback`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AgentEventDto {
    /// Monotonic event sequence number (`1, 2, ...`).
    pub seq: u64,
    /// Live session ID associated with the event, if session-scoped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live_session_id: Option<u32>,
    /// Event kind (`"session_ready"`, `"assistant_delta"`, `"tool_call"`, `"turn_complete"`, `"permission_requested"`, `"elicitation_requested"`, `"session_ended"`, `"sessions_refreshed"`).
    pub kind: String,
    /// Structured event payload.
    #[serde(default)]
    pub payload: Value,
}

/// Request parameters for `agents.poll_events` / `agents.wait_events`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AgentEventsPollRequest {
    /// Return events with `seq > after_seq`.
    #[serde(default)]
    pub after_seq: u64,
    /// Optional live session filter (`None` returns events for all live sessions).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live_session_id: Option<u32>,
    /// Maximum milliseconds to wait for new events (`0..=30000`, default `0` for immediate poll).
    #[serde(default)]
    pub timeout_ms: u64,
}

/// Response payload for `agents.poll_events` / `agents.wait_events`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AgentEventsPollResponse {
    /// Latest sequence number stored in the agent event ring.
    pub seq: u64,
    /// `true` when `events` is non-empty.
    pub has_new: bool,
    /// Ordered events with `seq > after_seq`.
    pub events: Vec<AgentEventDto>,
    /// Current summaries of all active live ACP sessions.
    pub live_sessions: Vec<LiveSessionSummaryDto>,
}
