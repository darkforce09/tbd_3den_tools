//! Pure zero-I/O mobility physics, Meijster 2D EDT, Lazy Theta* ground routing,
//! rotary NOE/LZ scanning, and tactical timing planners for TBD 3den Tools.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod distance_field;
pub mod error;
pub mod ground_routing;
pub mod kinematics;
pub mod rotary_routing;
pub mod tactical_planning;

#[cfg(test)]
mod tests;

pub use distance_field::meijster_edt_2d;
pub use error::{MobilityError, Result};
pub use ground_routing::{solve_ground_or_infantry, solve_infantry_route};
pub use kinematics::{
    AIR_RHO, DerivedDynamics, GRAVITY, IntegratedProfile, RouteStation, eval_infantry_speed_ms,
    fallback_spec_from_classname, format_mmss, integrate_longitudinal_profile,
    steady_directional_speed_ms,
};
pub use rotary_routing::{find_dismount_rp, find_landing_zones, solve_helicopter_route};
pub use tactical_planning::{
    ResolvedForceElement, compute_clash_points, compute_race_matrix, solve_route_pure,
};
