//! Ground, infantry, and rotary route planning DTOs (`mobility.solve_route`).

use crate::messages::mobility::helicopter_lz::HelicopterMissionDetails;
use crate::messages::mobility::vehicle_physics::VehiclePhysicsSpec;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Tactical routing mode for `mobility.solve_route`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RouteMode {
    /// Fastest physically passable hybrid route (uses paved roads, tracks, and cross-country shortcuts).
    #[default]
    Terrain,
    /// Pure cross-country off-road route (discourages riding along roads except at bridges).
    Offroad,
    /// Concealed tactical route avoiding `threat_origins` & exposed skylines, terminating at a defilade dismount RP + foot dash.
    Tactical,
    /// Road-preferred baseline route.
    Road,
}

/// Minute-by-minute phase-line tick along an integrated trajectory.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PhaseTick {
    /// Elapsed mission time in whole seconds (`60`, `120`, ...).
    pub time_s: u32,
    /// Formatted timestamp (`"T+01:00"`).
    pub label: String,
    /// Interpolated `[x, y]` world position in meters.
    pub xy: [f64; 2],
    /// Local speed in km/h at this timestamp.
    pub speed_kmh: f64,
}

/// Request parameters for `mobility.solve_route`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SolveRouteRequest {
    /// `CfgVehicles` class name (for example `"B_MRAP_01_F"`, `"B_Soldier_F"`, `"B_Heli_Transport_01_F"`).
    #[serde(default)]
    pub class_name: String,
    /// Optional placed 3DEN entity ID (automatically resolves `class_name` and `start_xy` when omitted).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entity_id: Option<i64>,
    /// Optional explicit physics override (used when offline or testing custom vehicle profiles).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub physics_override: Option<VehiclePhysicsSpec>,
    /// Start `[x, y]` world coordinates in meters (required unless `entity_id` is supplied).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_xy: Option<[f64; 2]>,
    /// Destination `[x, y]` world coordinates in meters.
    pub goal_xy: [f64; 2],
    /// Objective capture radius in meters (default `15.0`).
    #[serde(default = "default_cap_r")]
    pub cap_radius_m: f64,
    /// Routing mode (`terrain`, `offroad`, `tactical`, `road`).
    #[serde(default)]
    pub mode: RouteMode,
    /// Known enemy/AA/overwatch threat positions `[x, y]` to mask from in `tactical` and NOE modes.
    #[serde(default)]
    pub threat_origins: Vec<[f64; 2]>,
    /// Dismounted infantry load in kg (default `16.0`).
    #[serde(default = "default_gear_kg")]
    pub infantry_gear_kg: f64,
    /// Engine cold-start delay at `T=00:00` in seconds (default `1.6` for ground vehicles, `18.0` for helicopters).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cold_start_s: Option<f64>,
    /// Also solve the `road` baseline and report `time_saved_vs_road_s`.
    #[serde(default)]
    pub compare_road_baseline: bool,
    /// Project the solved route onto `[TBD AI Overlay]` in 3DEN.
    #[serde(default)]
    pub draw_in_eden: bool,
    /// Marker/polyline color when `draw_in_eden == true` (default `"ColorWEST"`).
    #[serde(default = "default_west_col")]
    pub draw_color: String,
}

/// Physics-integrated route and timing profile returned by `mobility.solve_route`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SolveRouteResponse {
    /// `true` if a physically passable route exists between `start_xy` and `goal_xy`.
    pub reachable: bool,
    /// Resolved vehicle/aircraft/infantry physics profile.
    pub spec: VehiclePhysicsSpec,
    /// Applied routing mode.
    pub mode: RouteMode,
    /// Total 3D distance along the route in meters.
    pub distance_m: f64,
    /// Total 3D distance in kilometers.
    pub distance_km: f64,
    /// Percentage of distance spent on paved/main roads or runways.
    pub paved_pct: f64,
    /// Percentage of distance spent on unpaved dirt tracks.
    pub track_pct: f64,
    /// Percentage of distance spent cross-country off-road (or in air for aircraft).
    pub offroad_pct: f64,
    /// Minimum horizontal obstacle clearance margin in meters along off-road segments.
    pub min_obs_clearance_m: f64,
    /// Vehicle wheel/rotor halt time in seconds.
    pub vehicle_halt_s: f64,
    /// Lead squad boots-on-objective arrival time in seconds (including dismount + tactical RP foot dash if `tactical`).
    pub lead_boots_s: f64,
    /// Formatted arrival timestamp (`"T+MM:SS"`).
    pub lead_boots_mmss: String,
    /// Seconds saved compared to the `road` baseline when `compare_road_baseline == true`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_saved_vs_road_s: Option<f64>,
    /// Average moving speed in km/h.
    pub avg_speed_kmh: f64,
    /// Peak longitudinal speed in km/h.
    pub peak_speed_kmh: f64,
    /// Concealed dismount rally point `[x, y]` when `mode == RouteMode::Tactical`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dismount_rp_xy: Option<[f64; 2]>,
    /// Ordered named settlements/hills passed within 480m.
    pub via_landmarks: Vec<String>,
    /// Minute-by-minute phase ticks (`T+01:00`, `T+02:00`, ...).
    pub phase_ticks: Vec<PhaseTick>,
    /// Decimated `[x, y]` route polyline vertices in world meters.
    pub points: Vec<[f64; 2]>,
    /// Helicopter LZ & multi-wave shuttle details when `spec.simulation` is rotary-wing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub helicopter: Option<HelicopterMissionDetails>,
}

fn default_cap_r() -> f64 {
    15.0
}
fn default_gear_kg() -> f64 {
    16.0
}
fn default_west_col() -> String {
    "ColorWEST".to_string()
}
