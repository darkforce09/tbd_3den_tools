//! Non-destructive `[TBD AI Overlay]` marker, polyline, and 3D comment DTOs.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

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

fn default_true() -> bool {
    true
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
