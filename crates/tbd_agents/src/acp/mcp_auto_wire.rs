//! Automatic `tbd_3den_tools` MCP server injection into ACP sessions.
//!
//! Hands `tbd_mcp` over stdio to every ACP `session/new`, `session/load`, `session/resume`,
//! and `session/fork` unless the workspace's `.mcp.json` already registers `"tbd_3den_tools"`.

use agent_client_protocol::v1::schema::{McpServer, McpServerStdio};
use std::path::Path;

/// Canonical MCP server name registered for TBD 3den Tools.
pub const TBD_MCP_SERVER_NAME: &str = "tbd_3den_tools";

/// Builds the [`McpServer`] list to hand to an ACP session in `workspace_root`.
///
/// Returns an empty list when `auto_wire` is `false`, `tbd_mcp_exe` is unknown, or
/// `project_mcp_json` already declares a `tbd_3den_tools` server under `mcpServers`.
pub fn build_tbd_mcp_servers(
    tbd_mcp_exe: Option<&Path>,
    project_mcp_json: Option<&str>,
    auto_wire: bool,
) -> Vec<McpServer> {
    if !auto_wire {
        return Vec::new();
    }
    let Some(exe) = tbd_mcp_exe else {
        return Vec::new();
    };
    if project_mcp_json.is_some_and(names_tbd_mcp_server) {
        return Vec::new();
    }
    vec![McpServer::Stdio(McpServerStdio::new(
        TBD_MCP_SERVER_NAME,
        exe,
    ))]
}

/// Returns `true` when `.mcp.json` content already registers `tbd_3den_tools` under `mcpServers`.
pub fn names_tbd_mcp_server(mcp_json_text: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(mcp_json_text)
        .ok()
        .and_then(|v| v.get("mcpServers")?.get(TBD_MCP_SERVER_NAME).map(|_| ()))
        .is_some()
}

/// Reads `<workspace_root>/.mcp.json` if present and readable.
pub fn read_project_mcp_json(workspace_root: &Path) -> Option<String> {
    std::fs::read_to_string(workspace_root.join(".mcp.json")).ok()
}
