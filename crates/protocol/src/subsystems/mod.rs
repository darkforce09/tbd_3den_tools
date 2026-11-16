//! Subsystem request/response payloads and router extension traits.

pub mod ai_bridge;
pub mod assets;
pub mod db;
pub mod editor;
pub mod mobility;
pub mod session;
pub mod terrain;
pub mod traits;
pub mod vision;

pub use traits::{
    AssetsSubsystem, EditorSubsystem, MobilitySubsystem, ProtocolError, SessionSubsystem,
    SubsystemHandler, TerrainSubsystem, VisionSubsystem, RESERVED_STEP2_SUBSYSTEMS,
    SUBSYSTEM_AI_BRIDGE, SUBSYSTEM_ASSETS, SUBSYSTEM_CHUNK, SUBSYSTEM_CORE, SUBSYSTEM_DB,
    SUBSYSTEM_EDITOR, SUBSYSTEM_MOBILITY, SUBSYSTEM_SESSION, SUBSYSTEM_TERRAIN, SUBSYSTEM_VISION,
};
