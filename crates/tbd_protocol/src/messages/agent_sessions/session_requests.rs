//! Interactive live ACP session lifecycle and turn-control request/response DTOs.

use crate::messages::agent_sessions::live_session::LiveSessionSummaryDto;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Request parameters for `agents.start_session`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct StartAgentSessionRequest {
    /// Provider key (`"claude"`, `"antigravity"`, `"gemini_cli"`, `"codex"`, `"opencode"`, `"goose"`, `"qwen"`).
    pub provider: String,
    /// Optional working directory (`cwd`); defaults to the workspace/mission root.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    /// Automatically inject `tbd_3den_tools` MCP server into the ACP session (`true` by default).
    #[serde(default = "default_true")]
    pub auto_wire_mcp: bool,
}

/// Request parameters for `agents.resume_session`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ResumeAgentSessionRequest {
    /// Provider key owning the session.
    pub provider: String,
    /// Provider-native ACP session ID to load/resume.
    pub acp_session_id: String,
    /// Optional working directory (`cwd`); defaults to the session's recorded `cwd` or workspace root.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    /// Automatically inject `tbd_3den_tools` MCP server into the resumed session (`true` by default).
    #[serde(default = "default_true")]
    pub auto_wire_mcp: bool,
}

/// Request parameters for `agents.fork_session`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ForkAgentSessionRequest {
    /// Source live session ID to fork from.
    pub live_session_id: u32,
    /// Optional ACP turn cursor ID to fork at.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor_id: Option<String>,
}

/// Response payload for `agents.start_session`, `agents.resume_session`, and `agents.fork_session`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct StartAgentSessionResponse {
    /// Newly created or resumed live session handle.
    pub session: LiveSessionSummaryDto,
}

/// Request parameters for `agents.send_prompt`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SendAgentPromptRequest {
    /// Target live session ID.
    pub live_session_id: u32,
    /// Prompt text to send to the agent.
    pub prompt: String,
    /// Automatically prepend the live 3DEN `EditorContextSnapshot` summary when connected (`false` by default).
    #[serde(default)]
    pub include_editor_context: bool,
}

/// Response payload for `agents.send_prompt`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SendAgentPromptResponse {
    /// `true` once accepted and queued/dispatched to the provider hub.
    pub dispatched: bool,
}

/// Request parameters for `agents.cancel_turn`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CancelAgentTurnRequest {
    /// Target live session ID.
    pub live_session_id: u32,
}

/// Response payload for `agents.cancel_turn`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CancelAgentTurnResponse {
    /// `true` once the cancel notification was dispatched.
    pub cancelled: bool,
}

/// Request parameters for `agents.set_mode`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SetAgentModeRequest {
    /// Target live session ID.
    pub live_session_id: u32,
    /// Target ACP mode identifier (for example `"plan"` or `"code"`).
    pub mode_id: String,
}

/// Request parameters for `agents.set_config`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SetAgentConfigRequest {
    /// Target live session ID.
    pub live_session_id: u32,
    /// ACP config option identifier (for example `"model"` or `"reasoning_effort"`).
    pub config_id: String,
    /// Target JSON value (string or boolean).
    pub value: Value,
}

/// Request parameters for `agents.respond_permission`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RespondPermissionRequest {
    /// Target live session ID.
    pub live_session_id: u32,
    /// Chosen `option_id` from [`crate::messages::agent_sessions::PermissionPromptDto::options`], or `None` to cancel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub option_id: Option<String>,
}

/// Request parameters for `agents.respond_elicitation`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct RespondElicitationRequest {
    /// Target live session ID.
    pub live_session_id: u32,
    /// Action (`"accept"`, `"decline"`, `"cancel"`).
    pub action: String,
    /// Optional structured form answers when `action == "accept"`.
    #[serde(default)]
    pub content: Value,
}

/// Request parameters for `agents.stop_session`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct StopAgentSessionRequest {
    /// Live session ID to close and detach.
    pub live_session_id: u32,
}

/// Response payload for `agents.stop_session`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct StopAgentSessionResponse {
    /// `true` once the stop command was dispatched.
    pub stopped: bool,
}

fn default_true() -> bool {
    true
}
