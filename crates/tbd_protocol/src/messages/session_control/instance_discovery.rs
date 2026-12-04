//! Multi-instance loopback bridge discovery DTOs (`session.list_instances`).

use crate::messages::ai_bridge::{DEFAULT_BRIDGE_PORT, DEFAULT_INSTANCE_PORT_SPAN};
use crate::messages::session_control::SessionMode;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Request parameters for `session.list_instances`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ListInstancesRequest {
    /// First loopback port to probe (default `19833`).
    #[serde(default = "default_start_port")]
    pub start_port: u16,
    /// Number of consecutive loopback ports to probe (`1..=64`, default `16`).
    #[serde(default = "default_port_count")]
    pub count: u16,
}

impl Default for ListInstancesRequest {
    fn default() -> Self {
        Self {
            start_port: DEFAULT_BRIDGE_PORT,
            count: DEFAULT_INSTANCE_PORT_SPAN,
        }
    }
}

/// Summary of one live Arma 3 instance discovered on loopback.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct InstanceSummary {
    /// Loopback TCP port (`127.0.0.1:<port>`).
    pub port: u16,
    /// Operating system process ID of the Arma 3 instance.
    pub pid: u32,
    /// Process-unique instance identifier written to its `.rpt` log.
    pub instance_id: String,
    /// Current lifecycle mode (`main_menu`, `eden_editor`, `mp_lobby`, `briefing`, `live_mission`, etc.).
    pub mode: SessionMode,
    /// Active `worldName`.
    pub world_name: String,
    /// Active `missionName`.
    pub mission_name: String,
    /// `true` when `isServer` is set on this instance.
    pub is_server: bool,
    /// `true` when `isMultiplayer` is set on this instance.
    pub is_multiplayer: bool,
    /// Engine `clientOwner` network ID (`2` on hosted server, `> 2` on MP clients).
    pub client_owner: i64,
    /// Currently open display IDDs on this instance.
    #[serde(default)]
    pub active_display_idds: Vec<i32>,
}

/// Response payload for `session.list_instances`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ListInstancesResponse {
    /// Live Arma 3 instances responding on loopback, sorted by `port`.
    pub instances: Vec<InstanceSummary>,
}

fn default_start_port() -> u16 {
    DEFAULT_BRIDGE_PORT
}

fn default_port_count() -> u16 {
    DEFAULT_INSTANCE_PORT_SPAN
}
