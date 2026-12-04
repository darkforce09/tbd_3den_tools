//! Request and response payloads for the modset-agnostic `mobility.*` physics
//! pathfinding, helicopter NOE/LZ, objective race matrix, and clash-point subsystem.

pub mod helicopter_lz;
pub mod route_planning;
pub mod tactical_timing;
pub mod vehicle_physics;

pub use helicopter_lz::{
    FindLzsRequest, FindLzsResponse, HelicopterMissionDetails, LandingZoneCandidate,
};
pub use route_planning::{PhaseTick, RouteMode, SolveRouteRequest, SolveRouteResponse};
pub use tactical_timing::{
    ClashPoint, ClashPointsRequest, ClashPointsResponse, ForceElementInput, ObjectiveRaceRow,
    RaceMatrixRequest, RaceMatrixResponse, RaceObjectiveInput,
};
pub use vehicle_physics::VehiclePhysicsSpec;
