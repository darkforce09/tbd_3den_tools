//! Helicopter landing zone and rotary shuttle mission DTOs (`mobility.find_lzs`).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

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

fn default_lz_radius() -> f64 {
    22.0
}
