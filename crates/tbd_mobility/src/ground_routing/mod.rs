//! Corridor-windowed Meijster 2D EDT + Anisotropic Any-Angle Lazy Theta* continuous
//! pathfinder + 22-iteration obstacle-repulsive elastic smoothing.

pub mod corridor_field;
pub mod edge_cost_evaluator;
pub mod elastic_smoother;
pub mod lazy_theta_star;

pub use elastic_smoother::{solve_ground_or_infantry, solve_infantry_route};
