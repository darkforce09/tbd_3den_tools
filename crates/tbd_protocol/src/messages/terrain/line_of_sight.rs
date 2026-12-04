//! 3D line-of-sight, 360-degree viewshed, and hull-down overwatch DTOs.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Single sightline query endpoint pair for `terrain.check_los`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct LosRayQuery {
    /// Observer `[x, y]` in world meters.
    pub from_xy: [f64; 2],
    /// Target `[x, y]` in world meters.
    pub to_xy: [f64; 2],
    /// Observer height above ground in meters (default `1.8`).
    #[serde(default = "default_obs_h")]
    pub observer_h_agl: f64,
    /// Target height above ground in meters (default `1.5`).
    #[serde(default = "default_tgt_h")]
    pub target_h_agl: f64,
}

/// Request parameters for `terrain.check_los` (supports single `from_xy`/`to_xy` or batch `rays`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct CheckLosRequest {
    /// Single-ray observer `[x, y]` in world meters (used when `rays` is empty).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_xy: Option<[f64; 2]>,
    /// Single-ray target `[x, y]` in world meters (used when `rays` is empty).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_xy: Option<[f64; 2]>,
    /// Observer eye height above ground in meters (default `1.8`).
    #[serde(default = "default_obs_h")]
    pub observer_h_agl: f64,
    /// Target height above ground in meters (default `1.5`).
    #[serde(default = "default_tgt_h")]
    pub target_h_agl: f64,
    /// Batch sightline queries (`>= 1` entries overrides single `from_xy`/`to_xy`).
    #[serde(default)]
    pub rays: Vec<LosRayQuery>,
    /// Treat tree canopies and bushes as sightline blockers (`true` by default).
    #[serde(default = "default_true")]
    pub include_trees: bool,
}

/// Per-ray 3D sightline evaluation result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct LosRayResult {
    /// Observer `[x, y, z_asl]` coordinates.
    pub from_xy_asl: [f64; 3],
    /// Target `[x, y, z_asl]` coordinates.
    pub to_xy_asl: [f64; 3],
    /// `true` when the sightline is unobstructed.
    pub clear: bool,
    /// Continuous visibility factor (`0.0..1.0`; from engine `checkVisibility` when live, else `1.0`/`0.0`).
    pub visibility: f64,
    /// 2D horizontal distance in meters.
    pub distance_2d_m: f64,
    /// 3D slant distance in meters.
    pub distance_3d_m: f64,
    /// Minimum vertical clearance above terrain along the ray in meters (negative when terrain blocks).
    pub min_terrain_clearance_m: f64,
    /// Blocker category (`"none"`, `"terrain"`, `"building"`, `"tree"`, `"wall"`, `"rock"`, etc.).
    pub blocker_type: String,
    /// Blocker model/class name when hit a 3D object.
    #[serde(default)]
    pub blocker_name: String,
    /// First obstruction `[x, y, z_asl]` (or `to_xy_asl` when clear).
    pub hit_pos_asl: [f64; 3],
    /// Evaluation source (`"engine_and_cache"` or `"rust_cache"`).
    pub source: String,
}

/// Response payload for `terrain.check_los`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct CheckLosResponse {
    /// Evaluated sightline results.
    pub results: Vec<LosRayResult>,
}

/// Request parameters for `terrain.viewshed`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ViewshedRequest {
    /// Observer `[x, y]` world coordinates in meters.
    pub observer_xy: [f64; 2],
    /// Observer eye height above ground in meters (default `1.8`).
    #[serde(default = "default_obs_h")]
    pub observer_h_agl: f64,
    /// Target height above ground in meters (default `1.5`).
    #[serde(default = "default_tgt_h")]
    pub target_h_agl: f64,
    /// Outer viewshed radius in meters (`50..3000`, default `900.0`).
    #[serde(default = "default_viewshed_range")]
    pub max_range_m: f64,
    /// Sample grid spacing in meters (default `30.0`).
    #[serde(default = "default_viewshed_step")]
    pub step_m: f64,
    /// Include tree foliage occlusion (`true` by default).
    #[serde(default = "default_true")]
    pub include_trees: bool,
}

/// Response payload for `terrain.viewshed`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ViewshedResponse {
    /// Observer `[x, y, z_asl]` world coordinates.
    pub observer_xy_asl: [f64; 3],
    /// Outer radius in meters.
    pub max_range_m: f64,
    /// Grid spacing in meters.
    pub step_m: f64,
    /// Grid dimension (`grid_rows.len()`).
    pub grid_dim: usize,
    /// Fraction (`0.0..1.0`) of in-range cells visible from the observer.
    pub visible_fraction: f64,
    /// Per-octant visibility fractions (`"N"`, `"NE"`, `"E"`, `"SE"`, `"S"`, `"SW"`, `"W"`, `"NW"`).
    pub sectors: BTreeMap<String, f64>,
    /// Row-major visibility matrix (`1` = visible, `0` = occluded, `-1` = outside radius).
    pub grid_rows: Vec<Vec<i8>>,
}

/// Request parameters for `terrain.find_overwatch`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FindOverwatchRequest {
    /// Objective `[x, y]` world coordinates to cover with fire/observation.
    pub target_xy: [f64; 2],
    /// Minimum standoff distance in meters (default `250.0`).
    #[serde(default = "default_ow_min_r")]
    pub min_range_m: f64,
    /// Maximum standoff distance in meters (default `1400.0`).
    #[serde(default = "default_ow_max_r")]
    pub max_range_m: f64,
    /// Observer weapon/optic height above ground in meters (default `2.0`).
    #[serde(default = "default_ow_obs_h")]
    pub observer_h_agl: f64,
    /// Target aimpoint height above ground in meters (default `1.6`).
    #[serde(default = "default_ow_tgt_h")]
    pub target_h_agl: f64,
    /// Maximum top spatially deduplicated positions to return (default `8`).
    #[serde(default = "default_ow_top_k")]
    pub top_k: usize,
    /// Project ranked overwatch markers directly onto `[TBD AI Overlay]` in 3DEN.
    #[serde(default)]
    pub mark_in_eden: bool,
}

/// Scored hull-down / elevated overwatch candidate returned by `terrain.find_overwatch`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct OverwatchPosition {
    /// Candidate `[x, y, z_asl]` coordinates in meters.
    pub pos_xy_asl: [f64; 3],
    /// Horizontal standoff distance to `target_xy` in meters.
    pub range_m: f64,
    /// Compass bearing from candidate to `target_xy` in degrees.
    pub bearing_to_target_deg: f64,
    /// Count of objective aimpoints (`0..=5`) with unobstructed hard-geometry sightlines.
    pub hard_los_aimpoints: usize,
    /// Count of objective aimpoints (`0..=5`) clear of both hard obstacles and tree foliage.
    pub foliage_clear_aimpoints: usize,
    /// Height advantage (`candidate_z - target_z`) in meters.
    pub elev_advantage_m: f64,
    /// Local ground slope in degrees.
    pub slope_deg: f64,
    /// `true` when terrain 20m behind the observer drops at least `0.6m` (reverse-slope hull-down defilade).
    pub hull_down_reverse_slope: bool,
    /// Count of buildings within 25m.
    pub buildings_25m: usize,
    /// Count of trees within 25m.
    pub trees_25m: usize,
    /// Count of walls and rocks within 25m.
    pub walls_rocks_25m: usize,
    /// Composite tactical score.
    pub score: f64,
}

/// Response payload for `terrain.find_overwatch`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FindOverwatchResponse {
    /// Target `[x, y, z_asl]` coordinates.
    pub target_xy_asl: [f64; 3],
    /// Total valid terrain candidates evaluated in the annulus.
    pub candidates_evaluated: usize,
    /// Ranked, spatially deduplicated (`>= 120m` apart) overwatch positions.
    pub positions: Vec<OverwatchPosition>,
}

fn default_true() -> bool {
    true
}
fn default_obs_h() -> f64 {
    1.8
}
fn default_tgt_h() -> f64 {
    1.5
}
fn default_viewshed_range() -> f64 {
    900.0
}
fn default_viewshed_step() -> f64 {
    30.0
}
fn default_ow_min_r() -> f64 {
    250.0
}
fn default_ow_max_r() -> f64 {
    1400.0
}
fn default_ow_obs_h() -> f64 {
    2.0
}
fn default_ow_tgt_h() -> f64 {
    1.6
}
fn default_ow_top_k() -> usize {
    8
}
