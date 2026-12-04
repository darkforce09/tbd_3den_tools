//! External mod AI tools declared through `CfgTBDTools` or the `tbd_3den_tools_registerTool`
//! CBA event, synced from SQF as one complete set and surfaced to MCP, OpenAI and OpenAPI.

use crate::wire::subsystem_namespaces::SUBSYSTEM_EXT;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Prefix that turns an external tool name into its exposed tool name (`ext_<name>`).
pub const EXTERNAL_TOOL_PREFIX: &str = "ext_";
/// Longest accepted external tool name, keeping `ext_<name>` inside OpenAI's 64-char limit.
pub const EXTERNAL_TOOL_NAME_MAX: usize = 48;
/// Default SQF handler timeout in seconds.
pub const EXTERNAL_TOOL_DEFAULT_TIMEOUT_S: u32 = 10;
/// Largest accepted SQF handler timeout in seconds (`tbd_mcp` gives up after 25 s).
pub const EXTERNAL_TOOL_MAX_TIMEOUT_S: u32 = 25;

/// One AI tool registered by an external mod.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ExternalToolDescriptor {
    /// Author tool name (`^[a-z0-9_]{1,48}$`), exposed as `ext_<name>`.
    pub name: String,
    /// Action-oriented description for LLM tool selection.
    pub description: String,
    /// JSON Schema of the tool arguments; must be an object schema (`"type": "object"`).
    pub input_schema: Value,
    /// SQF handler timeout in seconds (clamped to `1..=25`).
    #[serde(default = "default_timeout_s")]
    pub timeout_s: u32,
    /// Where the tool came from: `CfgTBDTools` class path or `runtime`.
    #[serde(default)]
    pub source: String,
}

fn default_timeout_s() -> u32 {
    EXTERNAL_TOOL_DEFAULT_TIMEOUT_S
}

/// Request parameters for `ai_bridge.set_external_tools`: the complete current tool set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SetExternalToolsRequest {
    /// Every registered external tool; replaces the previous set.
    #[serde(default)]
    pub tools: Vec<ExternalToolDescriptor>,
}

/// Response payload for `ai_bridge.set_external_tools`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SetExternalToolsResponse {
    /// Registry revision after the update.
    pub revision: u64,
    /// `true` when the set differed from the previous one.
    pub changed: bool,
    /// Tools dropped by validation, as `"<name>: <reason>"`.
    #[serde(default)]
    pub rejected: Vec<String>,
}

/// Response payload for `ai_bridge.list_external_tools` and `ai_bridge.wait_tools_changed`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ExternalToolsResponse {
    /// Registry revision; bumps whenever the tool set changes.
    pub revision: u64,
    /// Currently registered external tools.
    pub tools: Vec<ExternalToolDescriptor>,
}

/// Request parameters for `ai_bridge.wait_tools_changed` (long-poll).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ToolsChangedWaitRequest {
    /// Return as soon as the registry revision differs from this value.
    #[serde(default)]
    pub since_revision: u64,
    /// Maximum wait in milliseconds (capped at 30000).
    #[serde(default = "default_wait_ms")]
    pub timeout_ms: u64,
}

fn default_wait_ms() -> u64 {
    15_000
}

/// Request parameters for the SQF RPC `invoke_external_tool`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct InvokeExternalToolRequest {
    /// Author tool name (without the `ext_` prefix).
    pub tool: String,
    /// Tool arguments as received from the AI client.
    #[serde(default)]
    pub args: Value,
}

/// Validates an author tool name (`^[a-z0-9_]{1,48}$`).
pub fn is_valid_external_tool_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= EXTERNAL_TOOL_NAME_MAX
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// Router method for an author tool name (`ext.<name>`).
pub fn external_tool_method(name: &str) -> String {
    format!("{SUBSYSTEM_EXT}.{name}")
}
