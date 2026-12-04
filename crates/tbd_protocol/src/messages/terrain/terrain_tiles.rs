//! World initialization, `512m x 512m` tile upload, and `.wrp`/`.pbo` import DTOs.

use crate::messages::terrain::world_geometry::{
    AirportInfo, RoadSegment, StaticObstacle, SurfaceClassPhysics, WorldLocation,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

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
