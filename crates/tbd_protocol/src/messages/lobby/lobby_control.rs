//! Deterministic Arma 3 MP lobby inspection, slot selection, and continue DTOs (`lobby.*`).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Request parameters for `lobby.get_state`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LobbyGetStateRequest {}

/// Reference to a specific role slot in the MP lobby.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LobbySlotRef {
    /// Side identifier (`"blufor"`, `"opfor"`, `"indfor"`, `"civ"`, `"virtual"`).
    pub side: String,
    /// Squad name (for example `"Alpha 1-1"`).
    pub squad: String,
    /// Role label (for example `"1: Rifleman, group leader"`).
    pub role: String,
    /// Zero-based row index inside `CA_ValueRoles` (`IDC 109`).
    pub row_index: i32,
    /// Engine slot identifier (`lbValue` on `IDC 109`).
    pub slot_id: i32,
}

/// One playable role slot inside a squad in the MP lobby.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LobbyRoleSlot {
    /// Zero-based order of this role within its squad.
    pub role_index: usize,
    /// Engine slot identifier (`lbValue >= 0`).
    pub slot_id: i32,
    /// Exact row index inside `CA_ValueRoles` (`IDC 109`), scroll-independent.
    pub row_index: i32,
    /// Display label of the role (for example `"1: Rifleman, group leader"`).
    pub label: String,
    /// `true` when this instance is known to be slotted into this role.
    #[serde(default)]
    pub assigned_to_me: bool,
}

/// One squad group and its ordered role slots inside a side tab.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LobbySquadState {
    /// Zero-based order of this squad within its side.
    pub squad_index: usize,
    /// Squad header name (for example `"Alpha 1-1"`).
    pub name: String,
    /// Exact row index of the squad header inside `CA_ValueRoles` (`IDC 109`).
    pub row_index: i32,
    /// Ordered playable role slots belonging to this squad.
    pub roles: Vec<LobbyRoleSlot>,
}

/// One side tab in the MP Role Assignment lobby (`BLUFOR`, `OPFOR`, `INDFOR`, `CIV`, `VIRTUAL`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LobbySideState {
    /// Canonical side key (`"blufor"`, `"opfor"`, `"indfor"`, `"civ"`, `"virtual"`).
    pub side: String,
    /// Visible side button label.
    pub label: String,
    /// Side button IDC (`104`, `105`, `106`, `107`, `132`, or `131`).
    pub idc: i32,
    /// `true` when this side has playable slots enabled.
    pub enabled: bool,
    /// `true` when the side button is currently shown.
    pub shown: bool,
    /// Total number of squads under this side.
    pub squad_count: usize,
    /// Total number of playable role slots under this side.
    pub role_count: usize,
    /// Ordered squads and their roles (complete list regardless of scrollbar).
    pub squads: Vec<LobbySquadState>,
}

/// One player row in the MP lobby player list (`CA_ValuePool`, `IDC 114`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LobbyPlayerEntry {
    /// Zero-based order of this player in the lobby player list.
    pub index: usize,
    /// Player display name (for example `"[MOR]Sam (Host)"`).
    pub name: String,
    /// Displayed ping string.
    #[serde(default)]
    pub ping: String,
    /// Network owner ID (`lnbValue [_i, 0]`, `2` for hosted server).
    pub owner_id: i32,
    /// Assigned side (`"blufor"`, `"opfor"`, `"indfor"`, `"civ"`, `"virtual"`, or `"unassigned"`).
    pub side: String,
    /// `true` when the player is currently slotted into a role.
    pub slotted: bool,
    /// `true` when this player is the session host.
    pub is_host: bool,
    /// `true` when this entry corresponds to the local Arma 3 instance.
    pub is_me: bool,
    /// Known slot assignment for this player, when tracked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub known_slot: Option<LobbySlotRef>,
}

/// Complete deterministic snapshot of the MP Role Assignment lobby (`lobby.get_state`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LobbyStateResponse {
    /// `true` when `RscDisplayMultiplayerSetup` (`IDD 70`) is currently open.
    pub in_lobby: bool,
    /// Current lobby/pre-mission stage (`"host_settings"`, `"role_assignment"`, `"briefing"`, `"live_mission"`, `"eden_editor"`, `"other"`).
    pub active_stage: String,
    /// Mission name shown in the lobby.
    #[serde(default)]
    pub mission_name: String,
    /// Map / island name shown in the lobby.
    #[serde(default)]
    pub world_name: String,
    /// Local player name (`IDC 701`).
    #[serde(default)]
    pub my_name: String,
    /// `true` when the `OK` / `Continue` button (`IDC 1`) is currently enabled.
    pub can_continue: bool,
    /// Currently selected side tab (`"blufor"`, `"opfor"`, `"indfor"`, `"civ"`, `"virtual"`, or `""`).
    #[serde(default)]
    pub current_side: String,
    /// Currently highlighted row index in `CA_ValueRoles` (`IDC 109`).
    #[serde(default)]
    pub current_role_row: i32,
    /// Ordered sides with all squads and role slots (independent of scrollbar).
    #[serde(default)]
    pub sides: Vec<LobbySideState>,
    /// Ordered lobby players with their sides and slotting status.
    #[serde(default)]
    pub players: Vec<LobbyPlayerEntry>,
}

/// Request parameters for `lobby.select_slot`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LobbySelectSlotRequest {
    /// Target side (`"blufor"`, `"opfor"`, `"indfor"`, `"civ"`, `"virtual"`, or aliases `"west"`, `"east"`, `"guer"`, `"independent"`, `"civilian"`, `"spectator"`).
    pub side: String,
    /// Optional squad name (exact or case-insensitive substring match, for example `"Alpha 1-1"`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub squad: Option<String>,
    /// Optional zero-based squad index within `side`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub squad_index: Option<usize>,
    /// Optional role label (exact or case-insensitive substring match, for example `"Rifleman, group leader"`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    /// Optional zero-based role index within the matched squad.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role_index: Option<usize>,
    /// Optional direct `CA_ValueRoles` (`IDC 109`) row index override.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub row_index: Option<i32>,
}

/// Response payload for `lobby.select_slot`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LobbySelectSlotResponse {
    /// `true` when the local player is verified slotted into the requested role.
    pub ok: bool,
    /// Machine-readable status (`"slotted"`, `"already_slotted"`, `"slot_occupied_or_unavailable"`, `"not_in_lobby"`, `"not_found"`).
    pub status: String,
    /// Diagnostic explanation.
    pub message: String,
    /// Resolved target slot reference, when found.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected_slot: Option<LobbySlotRef>,
    /// Updated full lobby snapshot after the slot attempt (including refreshed player list and `can_continue`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lobby: Option<LobbyStateResponse>,
}

/// Request parameters for `lobby.continue`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LobbyContinueRequest {
    /// Milliseconds to wait for the next screen transition after activating Continue/OK (`0..=15000`, default `1500`).
    #[serde(default = "default_continue_wait_ms")]
    pub wait_ms: u64,
}

impl Default for LobbyContinueRequest {
    fn default() -> Self {
        Self {
            wait_ms: default_continue_wait_ms(),
        }
    }
}

/// Response payload for `lobby.continue`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LobbyContinueResponse {
    /// `true` when Continue/OK was enabled and activated cleanly (or already in live mission).
    pub ok: bool,
    /// Stage active before clicking Continue (`"host_settings"`, `"role_assignment"`, `"briefing"`, `"live_mission"`, `"other"`).
    pub from_stage: String,
    /// Stage active after waiting (`wait_ms`).
    pub current_stage: String,
    /// Display IDD on which Continue/OK was activated.
    pub display_idd: i32,
    /// Active display IDDs after the transition wait.
    #[serde(default)]
    pub active_display_idds: Vec<i32>,
    /// Diagnostic status or failure reason (for example `"not_slotted"` when `OK` is disabled).
    pub message: String,
}

fn default_continue_wait_ms() -> u64 {
    1500
}
