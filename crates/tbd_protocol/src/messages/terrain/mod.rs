//! Request and response payloads for the map-agnostic `terrain.*` subsystem.

pub mod line_of_sight;
pub mod map_digest;
pub mod terrain_tiles;
pub mod world_geometry;

pub use line_of_sight::{
    CheckLosRequest, CheckLosResponse, FindOverwatchRequest, FindOverwatchResponse, LosRayQuery,
    LosRayResult, OverwatchPosition, ViewshedRequest, ViewshedResponse,
};
pub use map_digest::{
    ChokepointSummary, MapDigestRequest, MapDigestResponse, ProminentPeak, RoadCorridorSummary,
};
pub use terrain_tiles::{
    ImportWrpRequest, ImportWrpResponse, TerrainTileData, UploadTilesRequest, UploadTilesResponse,
    WorldInitPayload, WorldInitResponse,
};
pub use world_geometry::{
    AirportInfo, BuildingFootprint, ObstacleCategory, RoadSegment, StaticObstacle,
    SurfaceClassPhysics, WorldLocation,
};
