//! Interactive `"Ask AI"` event stream and long-poll request/response payloads.

use crate::messages::editor::{FocusZone, LosProbeSnapshot, SelectedCounts, ViewshedProbeSnapshot};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Cursor terrain telemetry captured at the exact `"Ask AI"` right-click or `Ctrl+Shift+A` point.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AskAiCursorContext {
    /// World coordinates `[x, y, z_asl]` in meters.
    pub pos_xy_asl: [f64; 3],
    /// Local terrain slope angle in degrees.
    pub slope_deg: f64,
    /// Engine `surfaceType` string at `[x, y]`.
    pub surface_type: String,
    /// `true` if invoked from the 2D Map rather than the 3D viewport.
    pub map_open: bool,
}

/// Hovered 3DEN entity under the cursor when `"Ask AI"` was triggered.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct HoveredEntitySummary {
    /// Category (`"object"`, `"group"`, `"trigger"`, `"marker"`).
    pub entity_type: String,
    /// Numeric 3DEN entity ID, if applicable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    /// Class or marker type name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class_name: Option<String>,
    /// Editor variable name, callsign, or marker text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Side string (`"WEST"`, `"EAST"`, `"GUER"`, `"CIV"`), if applicable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub side: Option<String>,
    /// World coordinates `[x, y, z_asl]` in meters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pos_xy_asl: Option<[f64; 3]>,
    /// Compass heading in degrees.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dir_deg: Option<f64>,
    /// Unit count when hovering a group.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit_count: Option<usize>,
}

/// Immediate 50m radius cover summary sampled around the `"Ask AI"` cursor point.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LocalCoverSummary {
    /// Count of static buildings within 50m.
    pub buildings: usize,
    /// Sum of enterable `buildingPos` positions within 50m.
    pub enterable_positions: usize,
    /// Count of trees within 50m.
    pub trees: usize,
    /// Count of walls, fences, and rocks within 50m.
    pub walls_rocks: usize,
}

/// Interactive `"Ask AI"` event emitted by the 3DEN context menu or `Ctrl+Shift+A` modal dialog.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AskAiEvent {
    /// Monotonically increasing sequence number assigned by Rust (`1, 2, ...`).
    #[serde(default)]
    pub seq: u64,
    /// Engine `diag_tickTime` when submitted.
    pub tick_time: f64,
    /// Active `worldName`.
    pub world_name: String,
    /// Active `missionName`.
    pub mission_name: String,
    /// User prompt or quick-action instruction text.
    pub prompt: String,
    /// Action preset (`"custom"`, `"analyze"`, `"route"`, `"overwatch"`, `"focus_zone"`).
    #[serde(default = "default_custom_kind")]
    pub preset_kind: String,
    /// Target conversation hint (`"active"` or `"new"`).
    #[serde(default = "default_active_chat")]
    pub target_chat: String,
    /// Exact clicked/focused terrain coordinates, slope, and surface type.
    pub cursor: AskAiCursorContext,
    /// Hovered entity under the cursor, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hovered_entity: Option<HoveredEntitySummary>,
    /// Local cover counts within 50m of `cursor`.
    #[serde(default)]
    pub local_cover_50m: LocalCoverSummary,
    /// Summary counts of selected 3DEN entities.
    #[serde(default)]
    pub selected_counts: SelectedCounts,
    /// Active AI Focus Zone at submission time, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focus_zone: Option<FocusZone>,
    /// Active `Alt + Drag` sightline probe at submission time, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_los_probe: Option<LosProbeSnapshot>,
    /// Active `Alt + Click` viewshed probe at submission time, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_viewshed_probe: Option<ViewshedProbeSnapshot>,
}

/// Request parameters for `ai_bridge.push_event` invoked from SQF `fnc_sendAskEvent`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct BridgePushEventRequest {
    /// Event payload captured in 3DEN (`seq` is assigned/overwritten monotonically by Rust).
    pub event: AskAiEvent,
}

/// Response payload for `ai_bridge.push_event`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct BridgePushEventResponse {
    /// Assigned monotonic sequence ID.
    pub seq: u64,
}

/// Long-poll query parameters for `GET /events/wait` and `ai_bridge.wait_events`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct EventsWaitRequest {
    /// Return events strictly newer than `after_seq` (`0` returns any buffered events immediately).
    #[serde(default)]
    pub after_seq: u64,
    /// Maximum milliseconds to block waiting for a new event (`0..=30000`, default `15000`).
    #[serde(default = "default_wait_timeout")]
    pub timeout_ms: u64,
}

/// Long-poll response payload returned by `GET /events/wait` and `ai_bridge.wait_events`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct EventsWaitResponse {
    /// Latest sequence number stored in the bridge (`0` if no events have been emitted yet).
    pub seq: u64,
    /// `true` if `events` is non-empty.
    pub has_new: bool,
    /// Ordered events with `event.seq > after_seq`.
    pub events: Vec<AskAiEvent>,
}

fn default_custom_kind() -> String {
    "custom".to_string()
}

fn default_active_chat() -> String {
    "active".to_string()
}

fn default_wait_timeout() -> u64 {
    15_000
}
