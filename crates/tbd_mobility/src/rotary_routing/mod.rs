//! Rotary-wing landing zone scanning, ground dismount RP selection,
//! terrain-masked NOE corridors, and multi-wave shuttle schedules.

pub mod landing_zone_scanner;
pub mod noe_valley_corridor;

pub use landing_zone_scanner::{find_dismount_rp, find_landing_zones};
pub use noe_valley_corridor::solve_helicopter_route;
