//! Pure zero-I/O spatial terrain analysis engines operating on [`crate::world::TerrainWorld`].

pub mod focus_zone_geometry;
pub mod line_of_sight;
pub mod map_digest;
pub mod overwatch_finder;
pub mod raycast_3d;
pub mod viewshed_360;

pub use focus_zone_geometry::{build_focus_zone, inspect_zone_offline, point_in_zone};
pub use line_of_sight::{evaluate_los_batch, resolve_los_queries};
pub use map_digest::build_map_digest;
pub use overwatch_finder::find_overwatch;
pub use raycast_3d::raycast_3d;
pub use viewshed_360::compute_viewshed;
