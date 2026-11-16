//! Subsystem request/response payloads and router extension traits.

pub mod db;
pub mod traits;

pub use traits::{
    AssetsSubsystem, EditorSubsystem, MobilitySubsystem, ProtocolError, SubsystemHandler,
    TerrainSubsystem, VisionSubsystem, RESERVED_STEP2_SUBSYSTEMS, SUBSYSTEM_ASSETS,
    SUBSYSTEM_CHUNK, SUBSYSTEM_CORE, SUBSYSTEM_DB, SUBSYSTEM_EDITOR, SUBSYSTEM_MOBILITY,
    SUBSYSTEM_TERRAIN, SUBSYSTEM_VISION,
};
