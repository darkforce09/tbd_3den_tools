//! Request and response payloads for the modset-agnostic `assets.*` `CfgVehicles`
//! catalog and physics inspection subsystem.

use crate::subsystems::mobility::VehiclePhysicsSpec;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Request parameters for `assets.search`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AssetsSearchRequest {
    /// Case-insensitive substring matched against `class_name`, `display_name`, or `faction`.
    #[serde(default)]
    pub query: String,
    /// Optional side filter (`"WEST"`, `"EAST"`, `"GUER"`, `"CIV"`).
    #[serde(default)]
    pub side: String,
    /// Optional simulation filter (`"carx"`, `"tankx"`, `"helicopter"`, `"airplane"`, `"soldier"`, `"static"`).
    #[serde(default)]
    pub simulation: String,
    /// Minimum passenger `cargo_seats` required (`0` = any).
    #[serde(default)]
    pub min_cargo_seats: usize,
    /// Maximum matching classes to return (`1..200`, default `50`).
    #[serde(default = "default_limit")]
    pub limit: usize,
}

/// Compact `CfgVehicles` catalog entry returned by `assets.search`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AssetSummary {
    /// `CfgVehicles` class name.
    pub class_name: String,
    /// Localized display name.
    pub display_name: String,
    /// Side (`"WEST"`, `"EAST"`, `"GUER"`, `"CIV"`, `"EMPTY"`).
    pub side: String,
    /// `CfgFactionClasses` identifier.
    #[serde(default)]
    pub faction: String,
    /// Simulation category (`"carx"`, `"tankx"`, `"helicopterrtd"`, `"soldier"`, etc.).
    pub simulation: String,
    /// Maximum speed in km/h.
    pub max_speed_kmh: f64,
    /// Crew seat count.
    pub crew_seats: usize,
    /// Passenger cargo seat count.
    pub cargo_seats: usize,
}

/// Response payload for `assets.search`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AssetsSearchResponse {
    /// Matching `CfgVehicles` entries from the currently loaded modset.
    pub assets: Vec<AssetSummary>,
}

/// Request parameters for `assets.vehicle_spec`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct VehicleSpecRequest {
    /// `CfgVehicles` class name to inspect.
    pub class_name: String,
}

/// Response payload for `assets.vehicle_spec`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct VehicleSpecResponse {
    /// Exact physics, dimension, and seating parameters extracted from `CfgVehicles`.
    pub spec: VehiclePhysicsSpec,
}

fn default_limit() -> usize {
    50
}
