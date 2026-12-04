//! AI Focus Zone definitions and `editor.set_focus_zone` / `editor.inspect_zone` DTOs.

use crate::messages::editor::editor_context::{
    PlacedGroupSummary, PlacedMarkerSummary, PlacedObjectSummary,
};
use crate::messages::terrain::{BuildingFootprint, RoadSegment};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Geometry type of an interactive AI Focus Zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FocusZoneShape {
    /// Oriented bounding rectangle centered at `center_xy_asl`.
    Rectangle,
    /// Oriented ellipse centered at `center_xy_asl`.
    Ellipse,
    /// Arbitrary closed 2D polygon specified by `polygon_xy`.
    Polygon,
}

/// Active AI Focus Zone highlighted in 3DEN and inspected by AI planning tools.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FocusZone {
    /// Optional human-readable label for the focus zone.
    #[serde(default)]
    pub label: String,
    /// Origin of this zone (`"user_drag"`, `"rpc"`, `"selected_trigger"`, `"selected_marker"`, `"selection_bbox"`).
    #[serde(default)]
    pub source: String,
    /// Geometric shape of the zone.
    pub shape: FocusZoneShape,
    /// Center `[x, y, z_asl]` in world meters.
    pub center_xy_asl: [f64; 3],
    /// Full East-West width in meters (bounding box width for polygons).
    pub width_m: f64,
    /// Full North-South height in meters (bounding box height for polygons).
    pub height_m: f64,
    /// Clockwise compass rotation in degrees (for rectangles/ellipses).
    #[serde(default)]
    pub angle_deg: f64,
    /// Closed or open polygon `[x, y]` vertices when `shape` is [`FocusZoneShape::Polygon`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub polygon_xy: Vec<[f64; 2]>,
}

/// Request parameters for `editor.set_focus_zone`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SetFocusZoneRequest {
    /// Set `true` to clear the active focus zone.
    #[serde(default)]
    pub clear: bool,
    /// Optional zone label.
    #[serde(default)]
    pub label: String,
    /// Center `[x, y]` in world meters (used for rectangle/ellipse, or auto-computed from `polygon_xy`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub center_xy: Option<[f64; 2]>,
    /// Full rectangle/ellipse width in meters (default `400.0`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width_m: Option<f64>,
    /// Full rectangle/ellipse height in meters (default `400.0`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height_m: Option<f64>,
    /// Clockwise compass rotation in degrees.
    #[serde(default)]
    pub angle_deg: f64,
    /// Optional polygon `[x, y]` vertices (`>= 3` points sets polygon mode).
    #[serde(default)]
    pub polygon_xy: Vec<[f64; 2]>,
    /// Show a 3DEN toast notification when updating the focus zone.
    #[serde(default = "default_true")]
    pub notify: bool,
}

/// Response payload for `editor.set_focus_zone`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SetFocusZoneResponse {
    /// `true` if the focus zone was cleared.
    pub cleared: bool,
    /// Active focus zone after the update, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focus_zone: Option<FocusZone>,
}

/// Request parameters for `editor.inspect_zone`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct InspectZoneRequest {
    /// Optional center `[x, y]`; defaults to the active `effective_zone` or camera target.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub center_xy: Option<[f64; 2]>,
    /// Optional width in meters (default `400.0` when no active zone).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width_m: Option<f64>,
    /// Optional height in meters (default `400.0` when no active zone).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height_m: Option<f64>,
    /// Optional clockwise rotation angle in degrees.
    #[serde(default)]
    pub angle_deg: f64,
    /// Optional polygon `[x, y]` vertices overriding the rectangle.
    #[serde(default)]
    pub polygon_xy: Vec<[f64; 2]>,
    /// Elevation sample resolution per axis (`5..41`, default `17`).
    #[serde(default = "default_grid_steps")]
    pub grid_steps: usize,
}

/// Terrain, cover, building, road, and placed-entity summary inside an inspected zone.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct InspectZoneResponse {
    /// Inspected zone geometry.
    pub zone: FocusZone,
    /// Minimum terrain elevation in meters ASL inside the zone.
    pub min_elev_asl_m: f64,
    /// Maximum terrain elevation in meters ASL inside the zone.
    pub max_elev_asl_m: f64,
    /// Relief (`max_elev - min_elev`) in meters.
    pub relief_m: f64,
    /// Mean terrain slope in degrees.
    pub mean_slope_deg: f64,
    /// Maximum terrain slope in degrees.
    pub max_slope_deg: f64,
    /// Percentage breakdown of surface categories inside the zone.
    pub surface_breakdown_pct: BTreeMap<String, f64>,
    /// Count of static trees inside the zone.
    pub tree_count: usize,
    /// Count of walls, fences, and rock outcrops inside the zone.
    pub wall_rock_count: usize,
    /// Total enterable `buildingPos` garrison positions summed across buildings in the zone.
    pub total_building_positions: usize,
    /// Sampled elevation grid rows (`grid_steps x grid_steps`, South-to-North).
    pub elevation_grid_rows: Vec<Vec<f64>>,
    /// Buildings inside the zone with dimensions and enterable `buildingPos` counts.
    pub buildings: Vec<BuildingFootprint>,
    /// Road segments and exits crossing or inside the zone.
    pub roads: Vec<RoadSegment>,
    /// Placed 3DEN mission objects/vehicles inside the zone.
    pub mission_objects: Vec<PlacedObjectSummary>,
    /// Placed 3DEN groups whose leaders are inside the zone.
    pub mission_groups: Vec<PlacedGroupSummary>,
    /// Placed 3DEN markers inside or bordering the zone.
    pub mission_markers: Vec<PlacedMarkerSummary>,
}

fn default_true() -> bool {
    true
}

fn default_grid_steps() -> usize {
    17
}
