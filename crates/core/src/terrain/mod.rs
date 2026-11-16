//! Map-agnostic terrain, 3D obstacle, road graph, sightline, viewshed, overwatch,
//! and topological digest engine.

pub mod cache_db;
pub mod digest;
pub mod los;
pub mod store;
pub mod wrp_reader;

pub use cache_db::{sanitize_world_filename, TerrainCacheDb, TERRAIN_CACHE_SUBDIR};
pub use digest::execute_map_digest;
pub use los::{execute_check_los, execute_find_overwatch, execute_viewshed, raycast_3d_view};
pub use store::{TerrainReadView, WorldTerrainStore, TILE_SIZE_M};
pub use wrp_reader::{lzo1x_decompress_safe, read_wrp_or_pbo, ImportedWrpData};
