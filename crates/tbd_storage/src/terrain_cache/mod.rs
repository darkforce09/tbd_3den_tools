//! Isolated per-world SQLite terrain tile cache (`tbd_terrain_cache/<world>.db`).

pub mod world_tile_cache;

pub use world_tile_cache::{TERRAIN_CACHE_SUBDIR, WorldTileCache, sanitize_world_filename};
