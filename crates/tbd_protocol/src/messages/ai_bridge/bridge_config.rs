//! Configuration and health status payloads for `ai_bridge.configure` and `ai_bridge.status`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Default loopback TCP port hosted by `tbd_3den_tools_x64.dll` (`127.0.0.1:19833`).
pub const DEFAULT_BRIDGE_PORT: u16 = 19833;

/// Request parameters for `ai_bridge.configure` invoked from SQF CBA Settings on startup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct BridgeConfigureRequest {
    /// Whether the loopback HTTP/MCP bridge server is enabled.
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// Loopback TCP port on `127.0.0.1` (default `19833`).
    #[serde(default = "default_port")]
    pub port: u16,
    /// Optional local loopback webhook URL (`http://127.0.0.1:...`) notified on `"Ask AI"` events.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
}

/// Health and connectivity snapshot returned by `ai_bridge.status` and `GET /status`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct BridgeStatusResponse {
    /// Always `true` when the status query succeeded.
    pub ok: bool,
    /// Semantic version of `tbd_3den_tools_x64.dll`.
    pub extension_version: String,
    /// Wire protocol version (`1`).
    pub protocol_version: u32,
    /// `true` when the loopback TCP listener is actively bound on `127.0.0.1`.
    pub server_running: bool,
    /// Active loopback port (`19833` by default).
    pub port: u16,
    /// `true` when 3DEN has polled or pushed live state within the last 3 seconds.
    pub eden_live: bool,
    /// `true` when Arma 3 reports `is3DEN`.
    pub is_3den: bool,
    /// `true` when Arma 3 reports `is3DENPreview`.
    pub is_preview: bool,
    /// Active `worldName` (empty if no world is loaded yet).
    pub world_name: String,
    /// Active `worldSize` in meters (`0.0` if no world is loaded yet).
    pub world_size_m: f64,
    /// Active `missionName`.
    pub mission_name: String,
    /// Total number of SQF frame/callback polls observed in this session.
    pub poll_count: u64,
    /// Milliseconds elapsed since the last SQF heartbeat (`None` before first poll).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_poll_age_ms: Option<u64>,
    /// Number of `512m x 512m` terrain tiles currently loaded in memory for `world_name`.
    pub terrain_tiles_cached: usize,
    /// Registered subsystem namespaces in the core router.
    pub subsystems: Vec<String>,
}

fn default_true() -> bool {
    true
}

fn default_port() -> u16 {
    DEFAULT_BRIDGE_PORT
}
