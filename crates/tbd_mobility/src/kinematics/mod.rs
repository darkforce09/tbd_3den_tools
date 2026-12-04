//! Pure Newtonian vehicle dynamics, longitudinal velocity profile integration,
//! and offline class-name heuristic fallback specifications.

pub mod newtonian_dynamics;
pub mod vehicle_class_heuristics;
pub mod velocity_profile;

pub use newtonian_dynamics::{
    AIR_RHO, DerivedDynamics, GRAVITY, eval_infantry_speed_ms, format_mmss,
    steady_directional_speed_ms,
};
pub use vehicle_class_heuristics::fallback_spec_from_classname;
pub use velocity_profile::{IntegratedProfile, RouteStation, integrate_longitudinal_profile};
