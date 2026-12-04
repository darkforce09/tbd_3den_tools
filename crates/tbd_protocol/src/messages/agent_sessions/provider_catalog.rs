//! ACP agent provider discovery and capability DTOs (`agents.list_providers`).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Negotiated ACP capabilities for an agent provider.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ProviderCapabilitiesDto {
    /// Supports ACP `session/list`.
    #[serde(default)]
    pub list_sessions: bool,
    /// Supports ACP `session/load`.
    #[serde(default)]
    pub load_session: bool,
    /// Supports ACP `session/resume`.
    #[serde(default)]
    pub resume_session: bool,
    /// Supports ACP `session/fork`.
    #[serde(default)]
    pub fork_session: bool,
    /// Supports MCP server injection via `NewSessionRequest::mcp_servers`.
    #[serde(default)]
    pub mcp_stdio: bool,
}

/// Summary of an ACP agent provider discovered on the local computer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AgentProviderInfoDto {
    /// Stable provider key (`"claude"`, `"antigravity"`, `"gemini_cli"`, `"codex"`, `"opencode"`, `"goose"`, `"qwen"`).
    pub key: String,
    /// Human-readable display name.
    pub name: String,
    /// Command line used to launch the ACP adapter.
    pub command: String,
    /// `true` when the program is found on `PATH` or in a cached adapter folder.
    pub installed: bool,
    /// Reason the provider is unavailable, if not installed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub missing_reason: Option<String>,
    /// `true` when a warm multiplexed ACP hub is currently connected.
    pub connected: bool,
    /// Negotiated ACP capabilities (populated once connected).
    #[serde(default)]
    pub capabilities: ProviderCapabilitiesDto,
}

/// Request parameters for `agents.list_providers`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ListAgentProvidersRequest {
    /// Force a fresh `PATH` scan when `true`.
    #[serde(default)]
    pub refresh: bool,
}

/// Response payload for `agents.list_providers`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ListAgentProvidersResponse {
    /// Discovered ACP agent providers.
    pub providers: Vec<AgentProviderInfoDto>,
}
