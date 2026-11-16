//! Request and response payloads for the modset-agnostic `mobility.*` physics
//! pathfinding, helicopter NOE/LZ, objective race matrix, and clash-point subsystem.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Dynamic vehicle, aircraft, or infantry physics parameters derived from `CfgVehicles`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct VehiclePhysicsSpec {
    /// `CfgVehicles` class name (for example `"B_MRAP_01_F"`, `"UK3CB_ARD_O_BTR80a"`).
    pub class_name: String,
    /// Localized display name from `CfgVehicles`.
    #[serde(default)]
    pub display_name: String,
    /// Engine simulation type (`"carx"`, `"tankx"`, `"helicopterrtd"`, `"helicopterx"`, `"airplanex"`, `"soldier"`, `"shipx"`).
    pub simulation: String,
    /// Maximum road/cruise speed in km/h (`maxSpeed`).
    pub max_speed_kmh: f64,
    /// Engine power in kW (`enginePower`).
    pub engine_power_kw: f64,
    /// Peak engine torque in N*m (`peakTorque`).
    #[serde(default)]
    pub peak_torque_nm: f64,
    /// Combat mass in kg (`getMass` or config-derived).
    pub mass_kg: f64,
    /// Off-road terrain drag multiplier (`terrainCoef`; `0.0` for pure tracked `tankx`).
    #[serde(default = "default_terrain_coef")]
    pub terrain_coef: f64,
    /// Hull width in meters from `boundingBoxReal`.
    #[serde(default = "default_hull_w")]
    pub hull_width_m: f64,
    /// Hull length in meters from `boundingBoxReal`.
    #[serde(default = "default_hull_l")]
    pub hull_length_m: f64,
    /// Hull height in meters from `boundingBoxReal`.
    #[serde(default = "default_hull_h")]
    pub hull_height_m: f64,
    /// Main rotor radius in meters for helicopters (`0.0` for ground vehicles).
    #[serde(default)]
    pub rotor_radius_m: f64,
    /// `true` if the vehicle is amphibious (`canFloat > 0`).
    #[serde(default)]
    pub amphibious: bool,
    /// Dedicated crew/turret seats.
    #[serde(default)]
    pub crew_seats: usize,
    /// Passenger cargo seats (`transportSoldier` + FFV cargo turrets).
    #[serde(default)]
    pub cargo_seats: usize,
}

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

/// Multi-wave rotary-wing shuttle schedule returned when routing a helicopter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct HelicopterMissionDetails {
    /// Passenger capacity per wave (`cargo_seats`).
    pub pax_per_wave: usize,
    /// Closest rotor-clear landing zone `[x, y]`.
    pub fast_lz_xy: [f64; 2],
    /// Terrain-masked NOE landing zone `[x, y]`.
    pub masked_lz_xy: [f64; 2],
    /// Touchdown time at the selected LZ in seconds.
    pub touchdown_s: f64,
    /// Formatted touchdown timestamp (`"T+MM:SS"`).
    pub touchdown_mmss: String,
    /// Dismounted infantry dash distance from LZ to objective in meters.
    pub foot_dash_m: f64,
    /// Wave 2 hot-turnaround boots-on-objective time (`"T+MM:SS"`).
    pub wave2_boots_mmss: String,
    /// Wave 3 hot-turnaround boots-on-objective time (`"T+MM:SS"`).
    pub wave3_boots_mmss: String,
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

/// Candidate helicopter landing zone or ground dismount rally point.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct LandingZoneCandidate {
    /// World coordinates `[x, y, z_asl]` in meters.
    pub pos_xy_asl: [f64; 3],
    /// Distance from `target_xy` in meters.
    pub standoff_m: f64,
    /// Local terrain slope in degrees (`<= 12.0` for helicopter touchdown).
    pub slope_deg: f64,
    /// Verified obstacle-free horizontal radius in meters.
    pub clear_radius_m: f64,
    /// Count of `threat_origins` with unobstructed 3D LOS to a flaring helicopter (`8m` AGL) at this LZ.
    pub exposed_to_threats: usize,
}

/// Request parameters for `mobility.find_lzs`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FindLzsRequest {
    /// Objective `[x, y]` world coordinates in meters.
    pub target_xy: [f64; 2],
    /// Friendly approach origin `[x, y]` (biases LZs/RPs toward the friendly approach side).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub friendly_origin_xy: Option<[f64; 2]>,
    /// Optional `CfgVehicles` helicopter class name to derive rotor diameter from.
    #[serde(default)]
    pub helicopter_class: String,
    /// Required rotor-clear radius in meters (default `22.0` when `helicopter_class` is empty).
    #[serde(default = "default_lz_radius")]
    pub required_clear_radius_m: f64,
    /// Enemy AA / overwatch threat `[x, y]` coordinates checked via 3D LOS at `8m` AGL flare height.
    #[serde(default)]
    pub threat_origins: Vec<[f64; 2]>,
    /// Project discovered LZs & RP onto `[TBD AI Overlay]` in 3DEN.
    #[serde(default)]
    pub mark_in_eden: bool,
}

/// Response payload for `mobility.find_lzs`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FindLzsResponse {
    /// Closest physically rotor-clear landing zone.
    pub fast_lz: LandingZoneCandidate,
    /// Best terrain-masked landing zone (`250..750m` standoff) screened from `threat_origins`.
    pub masked_lz: LandingZoneCandidate,
    /// Concealed ground vehicle dismount rally point (`160..350m` standoff).
    pub dismount_rp_xy_asl: [f64; 3],
}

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

fn default_terrain_coef() -> f64 {
    1.5
}
fn default_hull_w() -> f64 {
    2.5
}
fn default_hull_l() -> f64 {
    5.5
}
fn default_hull_h() -> f64 {
    2.3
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
fn default_lz_radius() -> f64 {
    22.0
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
