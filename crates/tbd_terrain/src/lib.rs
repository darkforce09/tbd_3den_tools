//! Pure zero-I/O spatial terrain engine for TBD 3den Tools.
//!
//! Combines a passive Structure-of-Arrays [`world::TerrainWorld`], safe binary
//! `.pbo`/`.wrp`/`roads.shp` decoders in [`formats`], and pure geometric analysis
//! engines (3D LOS, viewshed, overwatch, map digest, focus-zone geometry) in [`analysis`].

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod analysis;
pub mod error;
pub mod formats;
pub mod world;

#[cfg(test)]
mod tests;

pub use analysis::{
    build_focus_zone, build_map_digest, compute_viewshed, evaluate_los_batch, find_overwatch,
    inspect_zone_offline, point_in_zone, raycast_3d,
};
pub use error::{Result, TerrainError};
pub use formats::{ImportedWrpData, lzo1x_decompress_safe, read_wrp_or_pbo};
pub use world::{
    OBSTACLE_CELL_M, ObstacleTable, ROAD_CELL_M, RoadTable, TILE_SIZE_M, TerrainWorld,
};
