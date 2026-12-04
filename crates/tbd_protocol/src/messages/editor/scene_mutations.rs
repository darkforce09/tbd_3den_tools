//! CSO-aware atomic 3DEN scene mutation DTOs (`editor.apply_ops`).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// CSO (Custom Simple Object) flags optionally applied when AI creates static objects via `editor.apply_ops`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CsoPlacementFlags {
    /// Sets `CSObject = true` (`"Create as simple object?"`).
    #[serde(default)]
    pub simple_object: bool,
    /// Sets `CSO_Align = true` (tilt simple object to terrain normal).
    #[serde(default)]
    pub align_to_terrain: bool,
    /// Sets `CSO_Super = true` (visual-only super-simple object).
    #[serde(default)]
    pub super_simple: bool,
    /// Sets `CSO_Local = true` (client-only zero-network simple object; default `true`).
    #[serde(default = "default_true")]
    pub create_locally: bool,
}

impl Default for CsoPlacementFlags {
    fn default() -> Self {
        Self {
            simple_object: false,
            align_to_terrain: false,
            super_simple: false,
            create_locally: true,
        }
    }
}

/// Atomic 3DEN scene mutation operation executed inside a single `collect3DENHistory` transaction.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum EditorMutationOp {
    /// Creates an Object, Unit, Vehicle, Logic, Trigger, or Marker in 3DEN.
    CreateEntity {
        /// 3DEN entity mode (`"Object"`, `"Logic"`, `"Trigger"`, `"Marker"`).
        #[serde(default = "default_object_mode")]
        mode: String,
        /// `CfgVehicles` / `CfgMarkers` / `CfgNonAIVehicles` class name.
        class_name: String,
        /// World `[x, y]` coordinates in meters.
        xy: [f64; 2],
        /// Height above ground in meters (default `0.0`).
        #[serde(default)]
        z_agl_m: f64,
        /// Compass heading in degrees (`0..360`).
        #[serde(default)]
        dir_deg: f64,
        /// Place vehicles empty (`true`) or crewed (`false`).
        #[serde(default = "default_true")]
        is_empty: bool,
        /// Align pitch/roll to terrain surface normal at `xy`.
        #[serde(default)]
        align_to_surface: bool,
        /// Full 3D orientation `[pitch, bank, yaw]` in degrees, written through the 3DEN `rotation` attribute (overrides `dir_deg` and `align_to_surface`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rotation: Option<[f64; 3]>,
        /// Place the entity on the terrain or object surface below `xy` (`z_agl_m` becomes the offset above it).
        #[serde(default)]
        snap_to_terrain: bool,
        /// Optional variable name attribute.
        #[serde(default)]
        name: String,
        /// Optional target 3DEN layer name.
        #[serde(default)]
        layer_name: String,
        /// Optional CSO optimization attributes (`CSObject`, `CSO_Align`, `CSO_Super`, `CSO_Local`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cso: Option<CsoPlacementFlags>,
    },
    /// Spawns a saved composition from the Global Composition Library (`tbd_3den_tools.db`) at `anchor_xy`.
    SpawnLibraryComposition {
        /// Normalized composition path in `tbd_3den_tools.db` (for example `"Bases/FOB_Alpha"`).
        path: String,
        /// Optional world `[x, y]` anchor to translate the composition's centroid to.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        anchor_xy: Option<[f64; 2]>,
        /// Optional target 3DEN layer name.
        #[serde(default)]
        layer_name: String,
    },
    /// Moves and/or rotates an existing 3DEN entity by its numeric ID.
    MoveEntity {
        /// Numeric 3DEN entity identifier.
        id: i64,
        /// New world `[x, y]` coordinates in meters.
        xy: [f64; 2],
        /// New height above ground in meters.
        #[serde(default)]
        z_agl_m: f64,
        /// Optional new compass heading in degrees.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        dir_deg: Option<f64>,
        /// Optional full 3D orientation `[pitch, bank, yaw]` in degrees (overrides `dir_deg`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rotation: Option<[f64; 3]>,
        /// Place the entity on the terrain or object surface below `xy` (`z_agl_m` becomes the offset above it).
        #[serde(default)]
        snap_to_terrain: bool,
    },
    /// Appends a waypoint to an existing 3DEN group.
    AddWaypoint {
        /// Numeric 3DEN group identifier.
        group_id: i64,
        /// Waypoint `[x, y]` world coordinates in meters.
        xy: [f64; 2],
        /// Waypoint class (`"Move"`, `"SAD"`, `"Unload"`, `"Hold"`, `"GetOut"`, etc.).
        #[serde(default = "default_wp_type")]
        waypoint_type: String,
    },
    /// Deletes one or more 3DEN entities by numeric ID.
    DeleteEntities {
        /// Entity IDs to delete.
        ids: Vec<i64>,
    },
    /// Moves the 3DEN 3D camera and 2D map view to focus on `xy`.
    FocusCamera {
        /// Target `[x, y]` world coordinates in meters.
        xy: [f64; 2],
        /// Camera altitude above ground in meters (default `180.0`).
        #[serde(default = "default_cam_alt")]
        alt_agl_m: f64,
    },
}

/// Request parameters for `editor.apply_ops`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ApplyOpsRequest {
    /// Ordered mutation operations executed atomically inside a single `Ctrl+Z` history entry.
    pub operations: Vec<EditorMutationOp>,
    /// History step label displayed in 3DEN's Undo/Redo list.
    #[serde(default = "default_history_title")]
    pub history_title: String,
}

/// Per-operation execution receipt returned inside [`ApplyOpsResponse`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AppliedOpResult {
    /// Operation tag (`"create_entity"`, `"spawn_library_composition"`, `"move_entity"`, etc.).
    pub op: String,
    /// `true` if the operation succeeded.
    pub ok: bool,
    /// Created or modified 3DEN entity ID, when applicable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    /// Number of affected entities (for deletes or library compositions).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,
    /// Diagnostic detail when `ok == false`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Response payload for `editor.apply_ops`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ApplyOpsResponse {
    /// Results matching each entry in [`ApplyOpsRequest::operations`].
    pub results: Vec<AppliedOpResult>,
}

fn default_true() -> bool {
    true
}
fn default_object_mode() -> String {
    "Object".to_string()
}
fn default_wp_type() -> String {
    "Move".to_string()
}
fn default_cam_alt() -> f64 {
    180.0
}
fn default_history_title() -> String {
    "AI Bridge: Scene Edit".to_string()
}
