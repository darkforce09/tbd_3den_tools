//! Modset-agnostic `CfgVehicles` physics, Meijster 2D EDT obstacle clearance,
//! Any-Angle Lazy Theta* routing, helicopter NOE/LZ planning, and race/clash solvers.

pub mod air;
pub mod edt;
pub mod kinematics;
pub mod tactical;
pub mod theta_star;

pub use air::{execute_find_lzs, find_dismount_rp, solve_helicopter_route};
pub use edt::meijster_edt_2d;
pub use kinematics::{
    eval_infantry_speed_ms, format_mmss, integrate_longitudinal_profile, resolve_vehicle_spec,
    steady_directional_speed_ms, DerivedDynamics, IntegratedProfile, RouteStation,
};
pub use tactical::{execute_clash_points, execute_race_matrix, execute_solve_route};
pub use theta_star::{solve_ground_or_infantry, solve_infantry_route};
