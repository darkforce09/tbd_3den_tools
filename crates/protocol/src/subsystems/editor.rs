//! Request and response payloads for the `editor.*` live 3DEN inspection,
//! interactive probe, focus zone, tactical overlay, Sweet Markers (`swt_markers_a3`),
//! and CSO-aware entity mutation subsystem.

use crate::subsystems::terrain::{BuildingFootprint, RoadSegment};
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

/// Marker item drawn into the non-destructive `[TBD AI Overlay]` 3DEN layer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct OverlayMarker {
    /// World X (East) coordinate in meters.
    pub x: f64,
    /// World Y (North) coordinate in meters.
    pub y: f64,
    /// Marker shape: `"ICON"` (default), `"RECTANGLE"`, or `"ELLIPSE"`.
    #[serde(default = "default_icon_shape")]
    pub shape: String,
    /// `CfgMarkers` icon class when `shape == "ICON"` (default `"mil_dot"`).
    #[serde(default = "default_marker_type")]
    pub marker_type: String,
    /// `CfgMarkerColors` color class (default `"ColorCIV"`).
    #[serde(default = "default_marker_color")]
    pub color: String,
    /// Area brush class for `"RECTANGLE"` / `"ELLIPSE"` (default `"SolidBorder"`).
    #[serde(default = "default_marker_brush")]
    pub brush: String,
    /// Visible marker label text.
    #[serde(default)]
    pub text: String,
    /// Icon scale (`0.1..2.5` for `"ICON"`) or semi-width in meters (for `"RECTANGLE"` / `"ELLIPSE"`).
    #[serde(default = "default_one")]
    pub a: f64,
    /// Icon scale (`0.1..2.5` for `"ICON"`) or semi-height in meters (for `"RECTANGLE"` / `"ELLIPSE"`).
    #[serde(default = "default_one")]
    pub b: f64,
    /// Clockwise rotation in degrees.
    #[serde(default)]
    pub angle_deg: f64,
    /// Opacity in `0.0..=1.0` (default `0.85`).
    #[serde(default = "default_alpha")]
    pub alpha: f64,
}

/// Multi-point vector polyline route or phase line drawn on the 3DEN map.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct OverlayPolyline {
    /// Ordered `[x, y]` world vertices (`>= 2` points).
    pub points: Vec<[f64; 2]>,
    /// `CfgMarkerColors` color class (default `"ColorWEST"`).
    #[serde(default = "default_west_color")]
    pub color: String,
    /// Opacity in `0.0..=1.0` (default `0.92`).
    #[serde(default = "default_poly_alpha")]
    pub alpha: f64,
}

/// Floating 3D/2D comment entity placed inside `[TBD AI Overlay]`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct OverlayComment {
    /// World X (East) coordinate in meters.
    pub x: f64,
    /// World Y (North) coordinate in meters.
    pub y: f64,
    /// Height above ground in meters (default `4.0`).
    #[serde(default = "default_comment_z")]
    pub z_agl_m: f64,
    /// Comment title text.
    pub text: String,
}

/// Request parameters for `editor.draw_overlay`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct DrawOverlayRequest {
    /// Clear any existing `[TBD AI Overlay]` markers, comments, and polylines first.
    #[serde(default)]
    pub clear_existing: bool,
    /// Icon and area markers to create inside `[TBD AI Overlay]`.
    #[serde(default)]
    pub markers: Vec<OverlayMarker>,
    /// Multi-point vector polylines to render on the 2D map.
    #[serde(default)]
    pub polylines: Vec<OverlayPolyline>,
    /// 3D/2D comment labels to place inside `[TBD AI Overlay]`.
    #[serde(default)]
    pub comments: Vec<OverlayComment>,
    /// Optional 3DEN banner notification text.
    #[serde(default)]
    pub notification: String,
}

/// Response payload for `editor.draw_overlay`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DrawOverlayResponse {
    /// 3DEN entity IDs created inside `[TBD AI Overlay]`.
    pub created_entity_ids: Vec<i64>,
    /// Dynamic polyline marker names created.
    pub created_polylines: Vec<String>,
}

/// Request parameters for `editor.clear_overlay`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ClearOverlayRequest {
    /// Also clear the active AI Focus Zone and interactive sightline/viewshed probes.
    #[serde(default = "default_true")]
    pub clear_probes_and_zone: bool,
}

/// Response payload for `editor.clear_overlay`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ClearOverlayResponse {
    /// `true` once overlay entities and polylines have been cleared.
    pub cleared: bool,
}

/// Single line inside a stacked Sweet Markers (`swt_markers_a3`) briefing card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SwtCardLine {
    /// `CfgMarkers` icon class name (for example `"mil_dot"`, `"b_motor_inf"`, `"hd_warning"`).
    #[serde(default = "default_swt_dot")]
    pub icon: String,
    /// `CfgMarkerColors` color class name.
    #[serde(default = "default_west_color")]
    pub color: String,
    /// Text string (automatically sanitized of `;` and newlines).
    pub text: String,
    /// Icon scale (`0.25..1.5`, default `0.75`).
    #[serde(default = "default_swt_scale")]
    pub scale: f64,
}

/// Stacked multi-line tactical annotation card for `editor.export_swt`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SwtCardSpec {
    /// Top-left `[x, y]` world anchor where the stacked card text is placed.
    pub card_xy: [f64; 2],
    /// Optional tactical map point `[x, y]` connected to the card by a thin pointer line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor_xy: Option<[f64; 2]>,
    /// Optional icon class placed at `anchor_xy`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor_icon: Option<String>,
    /// Optional color class for `anchor_icon` and the pointer line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor_color: Option<String>,
    /// Ordered lines rendered top-to-bottom.
    pub lines: Vec<SwtCardLine>,
}

/// Polyline route or phase line compiled into Sweet Markers line segments.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SwtRouteSpec {
    /// Dense or raw `[x, y]` route coordinates (simplified with Ramer-Douglas-Peucker).
    pub points: Vec<[f64; 2]>,
    /// `CfgMarkerColors` color class name.
    #[serde(default = "default_west_color")]
    pub color: String,
    /// Half-width of rendered SWT line segments in meters (default `7.5`).
    #[serde(default = "default_swt_line_hw")]
    pub half_width_m: f64,
    /// Render as dashed air/NOE/foot segments instead of solid ground segments.
    #[serde(default)]
    pub dashed: bool,
    /// Optional directional arrow label placed at mid-route (for example `"SUV 04:09"`).
    #[serde(default)]
    pub label: String,
}

/// Squad & vehicle ORBAT package row rendered into an SWT margin sidebar and optional map card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SwtOrbatEntry {
    /// Package title (for example `"1ST MECH PLATOON"`).
    pub package_name: String,
    /// Side (`"WEST"`, `"EAST"`, `"GUER"`).
    #[serde(default = "default_west_side")]
    pub side: String,
    /// `CfgMarkers` NATO symbol icon (`"b_motor_inf"`, `"o_armor"`, `"b_air"`, etc.).
    #[serde(default = "default_orbat_icon")]
    pub icon: String,
    /// `CfgMarkerColors` color class.
    #[serde(default = "default_west_color")]
    pub color: String,
    /// Assigned squad callsigns.
    #[serde(default)]
    pub groups: Vec<String>,
    /// Total personnel count across `groups`.
    #[serde(default)]
    pub unit_count: usize,
    /// Assigned vehicles and seat allocations (for example `"2x BTR-80A (20/20)"`).
    #[serde(default)]
    pub vehicle_assignment: String,
    /// Objective/task summary line.
    #[serde(default)]
    pub task_summary: String,
    /// Optional tactical map anchor `[x, y]` for this package.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor_xy: Option<[f64; 2]>,
}

/// Reported 2D bounding-box overlap between two SWT text labels before/after layout audit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SwtLabelOverlap {
    /// First colliding label text.
    pub label_a: String,
    /// Second colliding label text.
    pub label_b: String,
    /// `[overlap_x_m, overlap_y_m]` intersection dimensions in world meters.
    pub overlap_xy_m: [f64; 2],
}

/// Request parameters for `editor.export_swt`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ExportSwtRequest {
    /// Optional briefing title banner for the ORBAT sidebar.
    #[serde(default)]
    pub title: String,
    /// Routes and phase lines to compile into SWT line segments.
    #[serde(default)]
    pub routes: Vec<SwtRouteSpec>,
    /// Tactical cards to place on the map (automatically de-conflicted for 2D text collisions).
    #[serde(default)]
    pub cards: Vec<SwtCardSpec>,
    /// Explicit ORBAT entries to format into a framed margin sidebar.
    #[serde(default)]
    pub orbat: Vec<SwtOrbatEntry>,
    /// When `true` and `orbat` is empty, inspects live 3DEN placed groups & vehicles to build the ORBAT automatically.
    #[serde(default)]
    pub auto_orbat_from_3den: bool,
    /// Optional side filter (`"WEST"`, `"EAST"`, `"GUER"`, or `""` for all) when `auto_orbat_from_3den` is `true`.
    #[serde(default)]
    pub side_filter: String,
    /// Optional `[x, y]` top-left anchor for the framed ORBAT sidebar (auto-placed outside active routes/cards when omitted).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sidebar_top_left_xy: Option<[f64; 2]>,
    /// Base Ramer-Douglas-Peucker simplification tolerance in meters (default `32.0`, adaptively raised if needed to stay `<= 500` items).
    #[serde(default = "default_rdp_eps")]
    pub rdp_epsilon_m: f64,
    /// Copy the compiled SWT array string directly into the Arma 3 clipboard (`copyToClipboard`).
    #[serde(default = "default_true")]
    pub copy_to_clipboard: bool,
    /// Also project all compiled markers, routes, and card headers onto `[TBD AI Overlay]` in 3DEN.
    #[serde(default)]
    pub draw_in_eden: bool,
    /// Optional explicit modset `CfgMarkerColors` class list (queried live from Arma 3 when omitted).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub marker_colors_override: Vec<String>,
    /// Optional explicit modset `CfgMarkers` class list (queried live from Arma 3 when omitted).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub marker_types_override: Vec<String>,
}

/// Response payload for `editor.export_swt`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ExportSwtResponse {
    /// Copy-pasteable Sweet Markers array string (`<= 500` items, zero `;` characters).
    pub swt_clipboard_string: String,
    /// Total SWT marker tuples emitted (`<= 500`).
    pub marker_count: usize,
    /// Effective RDP simplification tolerance in meters used to fit the 500-item budget.
    pub effective_rdp_epsilon_m: f64,
    /// Number of `CfgMarkerColors` entries in the active modset table.
    pub modset_color_count: usize,
    /// Number of eligible `CfgMarkers` entries in the active modset table.
    pub modset_marker_count: usize,
    /// `true` if `copyToClipboard` was executed in Arma 3.
    pub copied_to_arma_clipboard: bool,
    /// Remaining 2D text overlaps after automatic layout de-confliction (`0` in normal layouts).
    pub remaining_overlaps: Vec<SwtLabelOverlap>,
}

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
fn default_grid_steps() -> usize {
    17
}
fn default_icon_shape() -> String {
    "ICON".to_string()
}
fn default_marker_type() -> String {
    "mil_dot".to_string()
}
fn default_marker_color() -> String {
    "ColorCIV".to_string()
}
fn default_marker_brush() -> String {
    "SolidBorder".to_string()
}
fn default_one() -> f64 {
    1.0
}
fn default_alpha() -> f64 {
    0.85
}
fn default_west_color() -> String {
    "ColorWEST".to_string()
}
fn default_poly_alpha() -> f64 {
    0.92
}
fn default_comment_z() -> f64 {
    4.0
}
fn default_swt_dot() -> String {
    "hd_dot".to_string()
}
fn default_swt_scale() -> f64 {
    0.75
}
fn default_swt_line_hw() -> f64 {
    7.5
}
fn default_west_side() -> String {
    "WEST".to_string()
}
fn default_orbat_icon() -> String {
    "b_motor_inf".to_string()
}
fn default_rdp_eps() -> f64 {
    32.0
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
