//! Request and response payloads for the map-agnostic `terrain.*` subsystem
//! (`init_world`, `upload_tiles`, `import_wrp`, `map_digest`, `check_los`,
//! `viewshed`, and `find_overwatch`).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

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

/// World initialization handshake uploaded from 3DEN (`terrain.init_world`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct WorldInitPayload {
    /// Engine `worldName` (for example `"Altis"`, `"Enoch"`, `"cup_chernarus_A3"`).
    pub world_name: String,
    /// Square world extent in meters (`worldSize`).
    pub world_size_m: f64,
    /// Native terrain heightmap vertex count per axis (`getTerrainInfo select 0`), if known.
    #[serde(default)]
    pub native_grid_dim: usize,
    /// Native terrain cell spacing in meters (`getTerrainInfo select 2`), if known.
    #[serde(default)]
    pub native_cell_m: f64,
    /// Optional coarse whole-map elevation grid dimension (`coarse_elev_cm.len() == dim * dim`).
    #[serde(default)]
    pub coarse_grid_dim: usize,
    /// Optional coarse whole-map elevations quantized in centimeters ASL (row-major South-to-North).
    #[serde(default)]
    pub coarse_elev_cm: Vec<i32>,
    /// All named settlements, hills, bases, and landmarks from `CfgWorlds >> Names`.
    #[serde(default)]
    pub locations: Vec<WorldLocation>,
    /// Modset `CfgSurfaces` friction definitions indexed by `0..surfaces.len()`.
    #[serde(default)]
    pub surfaces: Vec<SurfaceClassPhysics>,
    /// Primary and secondary airfields on this map.
    #[serde(default)]
    pub airports: Vec<AirportInfo>,
    /// Optional major arterial road segments pre-sampled at world init.
    #[serde(default)]
    pub arterial_roads: Vec<RoadSegment>,
}

/// Response payload for `terrain.init_world`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct WorldInitResponse {
    /// Initialized `worldName`.
    pub world_name: String,
    /// Number of cached `512m x 512m` tiles restored from the per-world SQLite disk cache.
    pub restored_tiles: usize,
    /// Number of named locations indexed.
    pub location_count: usize,
}

/// Spatial `512m x 512m` terrain, surface, road, and 3D obstacle tile (`terrain.upload_tiles`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct TerrainTileData {
    /// Tile X index (`floor(origin_x / 512.0)`).
    pub tile_x: i32,
    /// Tile Y index (`floor(origin_y / 512.0)`).
    pub tile_y: i32,
    /// South-West corner `[x0, y0]` in world meters.
    pub origin_xy: [f64; 2],
    /// Sample spacing in meters between adjacent elevation/surface vertices.
    pub step_m: f64,
    /// Vertex count per axis (`(512 / step_m) + 1`, so adjacent tiles share boundary vertices seamlessly).
    pub samples_per_axis: usize,
    /// Row-major (`iy * samples_per_axis + ix`) elevations in centimeters ASL.
    pub elev_cm: Vec<i32>,
    /// Row-major surface table index (`255` = water).
    pub surf_idx: Vec<u8>,
    /// Road segments intersecting this tile.
    #[serde(default)]
    pub roads: Vec<RoadSegment>,
    /// Static 3D terrain objects and buildings inside this tile.
    #[serde(default)]
    pub obstacles: Vec<StaticObstacle>,
}

/// Batch upload request for `terrain.upload_tiles`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct UploadTilesRequest {
    /// Target `worldName`.
    pub world_name: String,
    /// Uploaded spatial tiles.
    pub tiles: Vec<TerrainTileData>,
}

/// Response payload for `terrain.upload_tiles`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct UploadTilesResponse {
    /// Total tiles now cached for `world_name`.
    pub total_cached_tiles: usize,
}

/// Optional fast `.wrp` / `.pbo` binary ingestion request (`terrain.import_wrp`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ImportWrpRequest {
    /// Target `worldName` identifier to bind the imported terrain to.
    pub world_name: String,
    /// Filesystem path to an unencrypted `.wrp` or `.pbo` containing an `OPRW` terrain stream.
    pub path: String,
}

/// Response payload for `terrain.import_wrp`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ImportWrpResponse {
    /// Bound `worldName`.
    pub world_name: String,
    /// Parsed world extent in meters.
    pub world_size_m: f64,
    /// Heightmap dimension per axis.
    pub grid_dim: usize,
    /// Static 3D objects indexed from the `.wrp`.
    pub static_objects: usize,
    /// Road polylines imported from `roads.shp`, if present in the `.pbo`.
    pub road_polylines: usize,
}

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
fn default_mu_lat() -> f64 {
    0.75
}
fn default_digest_limit() -> usize {
    25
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
