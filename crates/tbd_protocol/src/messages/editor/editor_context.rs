//! Live 3DEN camera, selection, probe, and editor context snapshot DTOs.

use crate::messages::editor::focus_zone::FocusZone;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Active 3DEN camera and 2D map viewport telemetry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct CameraSnapshot {
    /// 3D camera world coordinates `[x, y, z_asl]` in meters.
    pub pos_xy_asl: [f64; 3],
    /// 3D camera height above terrain in meters.
    pub alt_atl_m: f64,
    /// Unit forward direction vector `[dx, dy, dz]` of the 3D camera.
    pub dir_vec: [f64; 3],
    /// Center-screen terrain intersection `[x, y, z_asl]` in 3D view.
    pub look_target_xy_asl: [f64; 3],
    /// Center of the 2D map control `[x, y, z_asl]` when open.
    pub map_center_xy_asl: [f64; 3],
    /// `true` when the 3DEN 2D Map (`IDC 51`) is currently visible.
    pub map_open: bool,
}

/// Summary of a placed 3DEN object or vehicle.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PlacedObjectSummary {
    /// Numeric 3DEN entity identifier (`get3DENEntityID`).
    pub id: i64,
    /// `CfgVehicles` class name.
    pub class_name: String,
    /// Editor variable name attribute, if assigned.
    #[serde(default)]
    pub name: String,
    /// Role description attribute, if assigned.
    #[serde(default)]
    pub description: String,
    /// Side string (`"WEST"`, `"EAST"`, `"GUER"`, `"CIV"`, `"EMPTY"`).
    #[serde(default)]
    pub side: String,
    /// World coordinates `[x, y, z_asl]` in meters.
    pub pos_xy_asl: [f64; 3],
    /// Height above ground level in meters.
    #[serde(default)]
    pub pos_atl_z: f64,
    /// Compass heading in degrees (`0..360`).
    #[serde(default)]
    pub dir_deg: f64,
}

/// Summary of a placed 3DEN AI/player squad group.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PlacedGroupSummary {
    /// Numeric 3DEN entity identifier.
    pub id: i64,
    /// Callsign / group ID (`groupId`).
    pub group_id: String,
    /// Side string (`"WEST"`, `"EAST"`, `"GUER"`, `"CIV"`).
    pub side: String,
    /// Number of units belonging to the group.
    pub unit_count: usize,
    /// Leader world coordinates `[x, y, z_asl]` in meters.
    pub leader_pos_xy_asl: [f64; 3],
}

/// Summary of a placed 3DEN trigger area.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PlacedTriggerSummary {
    /// Numeric 3DEN entity identifier.
    pub id: i64,
    /// Variable name attribute.
    #[serde(default)]
    pub name: String,
    /// Trigger display text attribute.
    #[serde(default)]
    pub text: String,
    /// Center world coordinates `[x, y, z_asl]`.
    pub center_xy_asl: [f64; 3],
    /// Semi-axis width `a` in meters.
    pub half_width_m: f64,
    /// Semi-axis height `b` in meters.
    pub half_height_m: f64,
    /// `true` for rectangular triggers, `false` for elliptical.
    pub is_rectangle: bool,
    /// Compass rotation angle in degrees.
    #[serde(default)]
    pub angle_deg: f64,
}

/// Summary of a placed 3DEN map marker.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PlacedMarkerSummary {
    /// Numeric 3DEN entity identifier.
    pub id: i64,
    /// Engine marker identifier string.
    pub marker_name: String,
    /// Visible marker label text.
    #[serde(default)]
    pub text: String,
    /// Marker shape (`"ICON"`, `"RECTANGLE"`, `"ELLIPSE"`, `"POLYLINE"`).
    pub shape: String,
    /// `CfgMarkers` icon type name.
    #[serde(default)]
    pub marker_type: String,
    /// `CfgMarkerColors` color class name.
    #[serde(default)]
    pub color: String,
    /// World coordinates `[x, y, z_asl]`.
    pub pos_xy_asl: [f64; 3],
    /// Marker `[a, b]` size/scale tuple.
    #[serde(default)]
    pub size_ab: [f64; 2],
    /// Compass rotation angle in degrees.
    #[serde(default)]
    pub angle_deg: f64,
}

/// Counts of currently selected 3DEN entities by category.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SelectedCounts {
    /// Selected object/unit/vehicle count.
    pub objects: usize,
    /// Selected group count.
    pub groups: usize,
    /// Selected trigger count.
    pub triggers: usize,
    /// Selected marker count.
    pub markers: usize,
}

/// Detailed lists of currently selected 3DEN entities.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SelectedEntities {
    /// Selected objects and units (capped for responsiveness).
    #[serde(default)]
    pub objects: Vec<PlacedObjectSummary>,
    /// Selected groups.
    #[serde(default)]
    pub groups: Vec<PlacedGroupSummary>,
    /// Selected triggers.
    #[serde(default)]
    pub triggers: Vec<PlacedTriggerSummary>,
    /// Selected markers.
    #[serde(default)]
    pub markers: Vec<PlacedMarkerSummary>,
}

/// Live `Alt + Drag` 3D sightline probe measured interactively by the user in 3DEN.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct LosProbeSnapshot {
    /// Observer `[x, y, z_asl]` world coordinates (including observer eye height).
    pub from_xy_asl: [f64; 3],
    /// Target `[x, y, z_asl]` world coordinates (including target height).
    pub to_xy_asl: [f64; 3],
    /// Observer height above ground in meters.
    pub observer_h_agl: f64,
    /// Target height above ground in meters.
    pub target_h_agl: f64,
    /// `true` if `lineIntersectsSurfaces` reported an unobstructed sightline.
    pub clear: bool,
    /// Continuous engine visibility factor (`0.0..1.0`) from `checkVisibility`.
    pub visibility: f64,
    /// 3D slant distance in meters.
    pub distance_3d_m: f64,
    /// Blocker classification (`"none"`, `"terrain"`, `"static_object"`, or `CfgVehicles` class).
    pub blocker_type: String,
    /// First intersection point `[x, y, z_asl]` when blocked, or `to_xy_asl` when clear.
    pub hit_pos_asl: [f64; 3],
}

/// Live `Alt + Click` 360-degree observer viewshed probe dropped by the user in 3DEN.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ViewshedProbeSnapshot {
    /// Observer `[x, y, z_asl]` world coordinates (including eye height).
    pub observer_xy_asl: [f64; 3],
    /// Observer eye height above ground in meters.
    pub observer_h_agl: f64,
    /// Outer scan radius in meters.
    pub max_range_m: f64,
    /// Overall fraction (`0.0..1.0`) of sampled points with clear sightlines.
    pub visible_fraction: f64,
    /// Per-octant visibility fraction (`"N"`, `"NE"`, `"E"`, `"SE"`, `"S"`, `"SW"`, `"W"`, `"NW"`).
    pub sectors: BTreeMap<String, f64>,
}

/// Request parameters for `editor.get_context`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct GetContextRequest {
    /// When `true`, forces a live main-thread refresh from 3DEN if connected rather than reading cached state.
    #[serde(default)]
    pub refresh: bool,
}

/// Complete live 3DEN editor context returned by `editor.get_context`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct EditorContextSnapshot {
    /// `true` when Arma 3 is currently inside the 3DEN editor.
    pub is_3den: bool,
    /// `true` when previewing the mission from 3DEN (`is3DENPreview`).
    pub is_preview: bool,
    /// Loaded terrain `worldName` (for example `"Altis"`, `"Enoch"`, `"cup_chernarus_A3"`).
    pub world_name: String,
    /// Loaded terrain dimension in meters (`worldSize`).
    pub world_size_m: f64,
    /// Current `missionName`.
    pub mission_name: String,
    /// Engine `diag_tickTime` when this snapshot was captured.
    pub tick_time: f64,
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
    /// Current mission simulation time (`time`).
    #[serde(default)]
    pub mission_time: f64,
    /// Currently open display IDDs (`allDisplays apply { ctrlIDD _x }`).
    #[serde(default)]
    pub active_display_idds: Vec<i32>,
    /// 3D camera and 2D map viewport positions.
    pub camera: CameraSnapshot,
    /// Explicit user/AI focus zone, if set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focus_zone: Option<FocusZone>,
    /// Effective focus zone (explicit `focus_zone` or implicit selection trigger/marker/bbox).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effective_zone: Option<FocusZone>,
    /// Active interactive `Alt + Drag` sightline probe, if placed by the user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_los_probe: Option<LosProbeSnapshot>,
    /// Active interactive `Alt + Click` viewshed pin, if placed by the user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_viewshed_probe: Option<ViewshedProbeSnapshot>,
    /// Counts of currently selected entities.
    pub selected_counts: SelectedCounts,
    /// Detailed selected entities.
    pub selected: SelectedEntities,
}
