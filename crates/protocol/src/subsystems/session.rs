//! Scalability boundary payloads for the `session.*` scenario preview and
//! multiplayer playtest controller subsystem.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Lifecycle state of the connected Arma 3 / 3DEN session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SessionMode {
    /// Arma 3 has not yet connected to the extension in this session.
    Disconnected,
    /// Loaded at the main menu outside 3DEN and mission play.
    MainMenu,
    /// Inside the 3DEN Eden Editor (`is3DEN && !is3DENPreview`).
    EdenEditor,
    /// Running a live scenario preview launched from 3DEN (`is3DENPreview`).
    MissionPreview,
    /// Running a standalone SP/MP mission session.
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
    /// Active `worldName`.
    pub world_name: String,
    /// Active `missionName`.
    pub mission_name: String,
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
    /// Launches scenario preview from 3DEN (`do3DENAction "MissionPreview"`).
    StartPreview,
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
