//! Scenario preview and 3DEN session lifecycle control DTOs (`session.*`).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Lifecycle state of the connected Arma 3 / 3DEN session.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SessionMode {
    /// Arma 3 has not yet connected to the extension in this session.
    #[default]
    Disconnected,
    /// Loaded at the main menu outside 3DEN and mission play.
    MainMenu,
    /// Inside the 3DEN Eden Editor (`is3DEN && !is3DENPreview`).
    EdenEditor,
    /// Inside MP host settings (`IDD 132`) or MP role assignment lobby (`IDD 52`).
    MpLobby,
    /// Inside SP or MP briefing screen (`IDD 37` / `IDD 53` / server get-ready).
    Briefing,
    /// Running a live scenario preview launched from 3DEN (`is3DENPreview`).
    MissionPreview,
    /// Running a standalone SP/MP mission session (`IDD 46`).
    LiveMission,
}

/// Request parameters for `session.status`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SessionStatusRequest {}

/// Response payload for `session.status`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SessionStatusResponse {
    /// Current session lifecycle state.
    pub mode: SessionMode,
    /// Process-unique instance identifier assigned to this Arma 3 instance.
    #[serde(default)]
    pub instance_id: String,
    /// Operating system process ID of the hosting Arma 3 process.
    #[serde(default)]
    pub pid: u32,
    /// Active loopback HTTP/MCP port bound by this instance.
    #[serde(default)]
    pub port: u16,
    /// Active `worldName`.
    pub world_name: String,
    /// Active `missionName`.
    pub mission_name: String,
    /// `true` when Arma 3 reports `isServer`.
    #[serde(default)]
    pub is_server: bool,
    /// `true` when Arma 3 reports `isDedicated`.
    #[serde(default)]
    pub is_dedicated: bool,
    /// `true` when Arma 3 reports `isMultiplayer`.
    #[serde(default)]
    pub is_multiplayer: bool,
    /// `true` when Arma 3 reports `hasInterface`.
    #[serde(default)]
    pub has_interface: bool,
    /// Engine `clientOwner` network ID (`2` on hosted server, `> 2` on MP clients, `0` outside MP).
    #[serde(default)]
    pub client_owner: i64,
    /// Currently open display IDDs (`allDisplays apply { ctrlIDD _x }`).
    #[serde(default)]
    pub active_display_idds: Vec<i32>,
    /// Resolved `.rpt` file path for this instance, if discovered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rpt_path: Option<String>,
    /// `true` when `ExtensionCallback` (`RVExtensionRegisterCallback`) is registered by the engine.
    pub callback_registered: bool,
    /// `true` when temporary `[TBD AI Overlay]` markers are automatically stashed/cleaned on play/export.
    pub overlay_play_safeguard_active: bool,
}

/// Action requested via `session.control` (scalability hook for automated playtesting).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SessionControlAction {
    /// Saves the open 3DEN mission (`do3DENAction "MissionSave"`), stripping temporary AI overlays first if configured.
    SaveMission,
    /// Launches singleplayer scenario preview from 3DEN (`do3DENAction "MissionPreview"`).
    StartPreview,
    /// Launches multiplayer hosted scenario preview from 3DEN (`do3DENAction "MissionPreviewMP"`).
    StartMpPreview,
    /// Ends the currently running mission (`endMission "END1"`).
    EndMission,
}

/// Request parameters for `session.control`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SessionControlRequest {
    /// Session lifecycle command to execute on the main 3DEN thread.
    pub action: SessionControlAction,
}

/// Response payload for `session.control`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SessionControlResponse {
    /// `true` if the action was dispatched to Arma 3.
    pub dispatched: bool,
    /// Diagnostic status message.
    pub message: String,
}
