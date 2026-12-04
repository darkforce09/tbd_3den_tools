//! Pure tactical route dispatch, objective arrival race matrix, and equal-time
//! meeting-engagement clash point planners.

pub mod clash_points;
pub mod race_matrix;
pub mod route_dispatcher;

pub use clash_points::compute_clash_points;
pub use race_matrix::{ResolvedForceElement, compute_race_matrix};
pub use route_dispatcher::solve_route_pure;
