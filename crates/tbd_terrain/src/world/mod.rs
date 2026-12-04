//! Passive in-memory spatial world data structures (`TerrainWorld`, SoA `ObstacleTable`,
//! `RoadTable`, and split-quad height/surface sampling).

pub mod obstacle_table;
pub mod road_table;
pub mod surface_sampling;
pub mod terrain_world;

pub use obstacle_table::{OBSTACLE_CELL_M, ObstacleTable};
pub use road_table::{ROAD_CELL_M, RoadTable};
pub use surface_sampling::{default_meadow_surface, default_surfaces, split_quad, water_surface};
pub use terrain_world::{DenseElevation, TILE_SIZE_M, TerrainWorld};
