//! Whole-map topological digest DTOs (`terrain.map_digest`).

use crate::messages::terrain::world_geometry::{AirportInfo, WorldLocation};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Request parameters for `terrain.map_digest`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct MapDigestRequest {
    /// Maximum settlements and peaks to include per category (default `25`).
    #[serde(default = "default_digest_limit")]
    pub max_items_per_category: usize,
}

/// Prominent elevation peak or ridgeline anchor reported in [`MapDigestResponse`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ProminentPeak {
    /// Peak name (from `CfgWorlds` or `"Peak <elev>m"`).
    pub name: String,
    /// World coordinates `[x, y, z_asl]` in meters.
    pub pos_xy_asl: [f64; 3],
}

/// Bridge or narrow terrain/water chokepoint reported in [`MapDigestResponse`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ChokepointSummary {
    /// Kind (`"bridge"`, `"mountain_pass"`, `"causeway"`).
    pub kind: String,
    /// World coordinates `[x, y, z_asl]`.
    pub pos_xy_asl: [f64; 3],
    /// Road type or width note.
    pub description: String,
    /// Nearest named location.
    pub near_location: String,
}

/// Major named road artery connecting key settlements on the map.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct RoadCorridorSummary {
    /// Summary label (for example `"Kavala <-> Pyrgos Main Road"`).
    pub label: String,
    /// Primary road type (`"MAIN ROAD"` or `"ROAD"`).
    pub road_type: String,
    /// Total segment length in kilometers, or corridor span.
    pub span_km: f64,
    /// Representative waypoints `[x, y]` along the corridor.
    pub sample_xy: Vec<[f64; 2]>,
}

/// Whole-map topological digest returned by `terrain.map_digest`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct MapDigestResponse {
    /// Active `worldName`.
    pub world_name: String,
    /// World size in meters (`world_size_m x world_size_m`).
    pub world_size_m: f64,
    /// Minimum land/sea-floor elevation in meters ASL.
    pub min_elev_asl_m: f64,
    /// Maximum peak elevation in meters ASL.
    pub max_elev_asl_m: f64,
    /// Approximate fraction (`0.0..1.0`) of the map covered by water (`elev < 0` or water surface).
    pub water_fraction: f64,
    /// Capital cities, cities, villages, and named military/industrial complexes.
    pub major_settlements: Vec<WorldLocation>,
    /// Airfields and airstrips.
    pub airfields: Vec<AirportInfo>,
    /// Highest and most prominent hills/peaks across the terrain.
    pub prominent_peaks: Vec<ProminentPeak>,
    /// Major road corridors.
    pub major_road_corridors: Vec<RoadCorridorSummary>,
    /// Bridges and chokepoints.
    pub bridges_and_chokepoints: Vec<ChokepointSummary>,
}

fn default_digest_limit() -> usize {
    25
}
