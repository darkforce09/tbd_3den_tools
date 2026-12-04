//! Core terrain world locations, surface physics, airfields, obstacles, and roads DTOs.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Named settlement, hill, military installation, or geographic feature from `CfgWorlds >> Names`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct WorldLocation {
    /// Config class identifier.
    #[serde(default)]
    pub config_id: String,
    /// Localized or config display name (for example `"Kavala"`, `"Devil's Castle"`).
    pub name: String,
    /// Location type (`"NameCityCapital"`, `"NameCity"`, `"NameVillage"`, `"NameLocal"`, `"Hill"`, `"Mount"`, `"Airport"`).
    pub kind: String,
    /// World coordinates `[x, y, z_asl]` in meters.
    pub pos_xy_asl: [f64; 3],
    /// Horizontal radius `a` in meters.
    #[serde(default)]
    pub radius_a_m: f64,
    /// Horizontal radius `b` in meters.
    #[serde(default)]
    pub radius_b_m: f64,
}

/// Physical friction and speed parameters extracted from `configFile >> "CfgSurfaces"`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SurfaceClassPhysics {
    /// `CfgSurfaces` class or normalized `#surfaceType` pattern token.
    pub name: String,
    /// Surface roughness factor (`rough` in `CfgSurfaces`, typically `0.005..0.25`).
    pub rough: f64,
    /// Engine maximum speed multiplier (`maxSpeedCoef` in `CfgSurfaces`, typically `0.70..1.00`).
    pub max_speed_coef: f64,
    /// Lateral cornering grip coefficient (`0.50..1.00`).
    #[serde(default = "default_mu_lat")]
    pub mu_lat: f64,
    /// `true` when this surface represents water.
    #[serde(default)]
    pub is_water: bool,
}

/// Primary or secondary airfield runway metadata extracted from `CfgWorlds`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AirportInfo {
    /// Descriptive name or config identifier.
    pub name: String,
    /// Touchdown / ILS reference coordinates `[x, y, z_asl]`.
    pub pos_xy_asl: [f64; 3],
    /// Approach / runway compass heading in degrees.
    #[serde(default)]
    pub heading_deg: f64,
}

/// Semantic obstacle category used for 3D raycasting, cover scoring, and Meijster EDT clearance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ObstacleCategory {
    /// Unclassified small static object.
    Other,
    /// Enterable or solid building/structure.
    Building,
    /// Masonry, concrete, H-barrier, or heavy wall.
    Wall,
    /// Crushable wooden/wire fence or shrub.
    Crushable,
    /// Natural rock or boulder.
    Rock,
    /// Standing tree (foliage canopy + physical trunk).
    Tree,
    /// Bush or low scrub (concealment + slight drag).
    Bush,
    /// Utility pole, tower mast, or streetlamp.
    Pole,
    /// Water pond static mesh.
    Pond,
    /// Placed 3DEN mission fortification or vehicle.
    MissionObject,
}

/// 3D static or placed obstacle stored in the spatial terrain cache.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct StaticObstacle {
    /// Engine or deterministic obstacle ID.
    #[serde(default)]
    pub id: u64,
    /// Obstacle category.
    pub category: ObstacleCategory,
    /// Optional `CfgVehicles` class or `.p3d` stem name.
    #[serde(default)]
    pub name: String,
    /// Base world coordinates `[x, y, z_asl]` in meters.
    pub pos_xy_asl: [f64; 3],
    /// Canopy / bounding horizontal radius in meters (used for sightline occlusion).
    pub radius_m: f64,
    /// Physical collision trunk/footprint radius in meters (used for vehicle EDT clearance).
    pub phys_radius_m: f64,
    /// Total height in meters above `pos_xy_asl[2]`.
    pub height_m: f64,
    /// Compass yaw angle in degrees.
    #[serde(default)]
    pub yaw_deg: f64,
    /// Count of enterable `buildingPos` positions (`> 0` for garrisonable buildings).
    #[serde(default)]
    pub enterable_positions: usize,
}

/// Detailed building footprint returned by `editor.inspect_zone`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct BuildingFootprint {
    /// `CfgVehicles` class name (or model stem when classless).
    pub class_name: String,
    /// `.p3d` model name, if known.
    #[serde(default)]
    pub model: String,
    /// World coordinates `[x, y, z_asl]` in meters.
    pub pos_xy_asl: [f64; 3],
    /// Compass heading in degrees.
    pub dir_deg: f64,
    /// Bounding-box `[width_x, length_y, height_z]` dimensions in meters.
    pub dims_xyz_m: [f64; 3],
    /// Number of enterable interior `buildingPos` nodes.
    pub enterable_positions: usize,
}

/// Directed/undirected engine road or bridge segment from `getRoadInfo` or `roads.shp`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct RoadSegment {
    /// Road classification (`"MAIN ROAD"`, `"ROAD"`, `"TRACK"`, `"TRAIL"`, `"RUNWAY"`).
    pub road_type: String,
    /// Full roadway width in meters.
    pub width_m: f64,
    /// `true` when this segment spans a bridge over water or a ravine.
    #[serde(default)]
    pub is_bridge: bool,
    /// Segment start `[x, y, z_asl]` in world meters.
    pub beg_xy_asl: [f64; 3],
    /// Segment end `[x, y, z_asl]` in world meters.
    pub end_xy_asl: [f64; 3],
}

fn default_mu_lat() -> f64 {
    0.75
}
