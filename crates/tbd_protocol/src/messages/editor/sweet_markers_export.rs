//! Sweet Markers (`swt_markers_a3`) briefing cards, routes, ORBAT sidebars, and export DTOs.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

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

fn default_true() -> bool {
    true
}
fn default_west_color() -> String {
    "ColorWEST".to_string()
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
