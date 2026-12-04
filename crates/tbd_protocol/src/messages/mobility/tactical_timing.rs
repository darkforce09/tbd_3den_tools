//! Objective arrival race matrix and meeting-engagement clash point DTOs.

use crate::messages::mobility::vehicle_physics::VehiclePhysicsSpec;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Force packet entry supplied to `mobility.race_matrix` or `mobility.clash_points`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ForceElementInput {
    /// Human-readable label (for example `"BLUFOR SUV Recon"`).
    pub label: String,
    /// Side identifier (`"WEST"`, `"EAST"`, `"GUER"`).
    #[serde(default = "default_west_side")]
    pub side: String,
    /// `CfgVehicles` class name.
    pub class_name: String,
    /// Optional explicit physics override.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub physics_override: Option<VehiclePhysicsSpec>,
    /// Start `[x, y]` coordinates in meters.
    pub start_xy: [f64; 2],
    /// Number of vehicles in this packet (`>= 1`).
    #[serde(default = "default_count_one")]
    pub count: usize,
}

/// Objective specification supplied to `mobility.race_matrix`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct RaceObjectiveInput {
    /// Short identifier (for example `"obj_alpha"`).
    pub id: String,
    /// Display name.
    pub name: String,
    /// Center `[x, y]` coordinates in meters.
    pub xy: [f64; 2],
    /// Capture zone radius in meters (default `20.0`).
    #[serde(default = "default_race_cap_r")]
    pub cap_radius_m: f64,
}

/// Request parameters for `mobility.race_matrix`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct RaceMatrixRequest {
    /// Side A force elements (auto-discovered from placed `WEST` vehicles/groups in 3DEN when `auto_from_3den == true` and empty).
    #[serde(default)]
    pub side_a_forces: Vec<ForceElementInput>,
    /// Side B force elements (auto-discovered from placed `EAST`/`GUER` vehicles/groups in 3DEN when `auto_from_3den == true` and empty).
    #[serde(default)]
    pub side_b_forces: Vec<ForceElementInput>,
    /// Automatically discover placed vehicles & infantry spawns from live 3DEN when force lists are empty.
    #[serde(default)]
    pub auto_from_3den: bool,
    /// Objectives to evaluate arrival races against.
    pub objectives: Vec<RaceObjectiveInput>,
}

/// Per-objective arrival race outcome in [`RaceMatrixResponse`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ObjectiveRaceRow {
    /// Objective identifier.
    pub objective_id: String,
    /// Objective display name.
    pub objective_name: String,
    /// Fastest Side A element label and formatted ETA.
    pub side_a_fastest: String,
    /// Fastest Side A arrival in seconds.
    pub side_a_fastest_s: f64,
    /// Fastest Side A ground-only arrival in seconds (`None` if Side A only fielded aircraft).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub side_a_fastest_ground_s: Option<f64>,
    /// Fastest Side B element label and formatted ETA.
    pub side_b_fastest: String,
    /// Fastest Side B arrival in seconds.
    pub side_b_fastest_s: f64,
    /// Fastest Side B ground-only arrival in seconds (`None` if Side B only fielded aircraft).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub side_b_fastest_ground_s: Option<f64>,
    /// Side arriving first overall (`"SIDE_A"` or `"SIDE_B"`).
    pub first_to_arrive: String,
    /// Arrival margin `|T_B - T_A|` in seconds.
    pub advantage_seconds: f64,
    /// Ground-only winner (`"SIDE_A"`, `"SIDE_B"`, or `"N/A"`).
    pub ground_only_winner: String,
}

/// Response payload for `mobility.race_matrix`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct RaceMatrixResponse {
    /// Evaluated objective race rows.
    pub rows: Vec<ObjectiveRaceRow>,
}

/// Request parameters for `mobility.clash_points` (equal-time meeting-engagement solver).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ClashPointsRequest {
    /// Side A lead maneuver element.
    pub force_a: ForceElementInput,
    /// Side B opposing maneuver element.
    pub force_b: ForceElementInput,
    /// Maximum `|T_A - T_B|` arrival-time difference in seconds to qualify as an equal-time clash point (default `6.0`).
    #[serde(default = "default_clash_tol")]
    pub tolerance_s: f64,
    /// Minimum spatial separation in meters between reported clash points along the front (default `650.0`).
    #[serde(default = "default_clash_sep")]
    pub min_separation_m: f64,
    /// Project clash diamonds onto `[TBD AI Overlay]` in 3DEN.
    #[serde(default)]
    pub mark_in_eden: bool,
}

/// Predicted equal-time meeting-engagement point where `T_A(x,y) ~= T_B(x,y)`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ClashPoint {
    /// World coordinates `[x, y, z_asl]` in meters.
    pub pos_xy_asl: [f64; 3],
    /// Predicted meeting engagement timestamp in seconds.
    pub clash_time_s: f64,
    /// Formatted timestamp (`"T+MM:SS"`).
    pub clash_time_mmss: String,
    /// Nearest named town, crossroads, or hill.
    pub near_landmark: String,
    /// Summary label (`"<force_a> vs <force_b>"`).
    pub description: String,
}

/// Response payload for `mobility.clash_points`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ClashPointsResponse {
    /// Spatially deduplicated equal-time meeting-engagement points ordered chronologically.
    pub clash_points: Vec<ClashPoint>,
}

fn default_west_side() -> String {
    "WEST".to_string()
}
fn default_count_one() -> usize {
    1
}
fn default_race_cap_r() -> f64 {
    20.0
}
fn default_clash_tol() -> f64 {
    6.0
}
fn default_clash_sep() -> f64 {
    650.0
}
