//! Dynamic `CfgVehicles` physics specification DTO.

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
