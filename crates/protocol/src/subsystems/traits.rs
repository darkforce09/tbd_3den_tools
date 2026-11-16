//! Router dispatch traits and domain subsystem boundaries for TBD 3den Tools.

use crate::envelope::ErrorCode;
use serde_json::Value;
use std::fmt;

/// Core lifecycle & health subsystem namespace (`core.*`).
pub const SUBSYSTEM_CORE: &str = "core";
/// Chunked payload retrieval subsystem namespace (`chunk.*`).
pub const SUBSYSTEM_CHUNK: &str = "chunk";
/// Persistent SQLite composition library subsystem namespace (`db.*`).
pub const SUBSYSTEM_DB: &str = "db";
/// Bidirectional SQF <-> Rust AI Bridge coordination subsystem namespace (`ai_bridge.*`).
pub const SUBSYSTEM_AI_BRIDGE: &str = "ai_bridge";
/// Live 3DEN entity/layer/attribute manipulation subsystem namespace (`editor.*`).
pub const SUBSYSTEM_EDITOR: &str = "editor";
/// Map-agnostic elevation, surface normal, road, and LOS query namespace (`terrain.*`).
pub const SUBSYSTEM_TERRAIN: &str = "terrain";
/// Generic vehicle/infantry route and traversal timing namespace (`mobility.*`).
pub const SUBSYSTEM_MOBILITY: &str = "mobility";
/// Modset-agnostic `CfgVehicles` and 3DEN asset catalog namespace (`assets.*`).
pub const SUBSYSTEM_ASSETS: &str = "assets";
/// Viewport and AI Focus Area visual capture namespace (`vision.*`).
pub const SUBSYSTEM_VISION: &str = "vision";
/// Scenario preview and multiplayer playtest controller namespace (`session.*`).
pub const SUBSYSTEM_SESSION: &str = "session";

/// Subsystem namespaces reserved for the AI Bridge so unregistered calls return
/// [`ErrorCode::SubsystemUnavailable`] rather than [`ErrorCode::UnknownSubsystem`].
pub const RESERVED_STEP2_SUBSYSTEMS: &[&str] = &[
    SUBSYSTEM_AI_BRIDGE,
    SUBSYSTEM_EDITOR,
    SUBSYSTEM_TERRAIN,
    SUBSYSTEM_MOBILITY,
    SUBSYSTEM_ASSETS,
    SUBSYSTEM_VISION,
    SUBSYSTEM_SESSION,
];

/// Domain error returned by a [`SubsystemHandler`] implementation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtocolError {
    /// Machine-readable error category.
    pub code: ErrorCode,
    /// Human-readable error message.
    pub message: String,
}

impl ProtocolError {
    /// Constructs a new [`ProtocolError`].
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

impl fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.code, self.message)
    }
}

impl std::error::Error for ProtocolError {}

/// Uniform pluggable subsystem interface registered with the core router.
pub trait SubsystemHandler: Send + Sync {
    /// Subsystem prefix before the `.` separator (for example `"db"` or `"editor"`).
    fn namespace(&self) -> &'static str;

    /// Executes `action` (the suffix after `<namespace>.`) with JSON `params`.
    fn dispatch(&self, action: &str, params: Value) -> Result<Value, ProtocolError>;
}

/// Extension point for live 3DEN scene inspection and entity/attribute editing (`editor.*`).
pub trait EditorSubsystem: Send + Sync {
    /// Dispatches an `editor.<action>` command.
    fn handle_editor(&self, action: &str, params: Value) -> Result<Value, ProtocolError>;
}

/// Extension point for map-agnostic terrain, road graph, and line-of-sight queries (`terrain.*`).
pub trait TerrainSubsystem: Send + Sync {
    /// Dispatches a `terrain.<action>` command.
    fn handle_terrain(&self, action: &str, params: Value) -> Result<Value, ProtocolError>;
}

/// Extension point for generic mobility and route-timing analysis (`mobility.*`).
pub trait MobilitySubsystem: Send + Sync {
    /// Dispatches a `mobility.<action>` command.
    fn handle_mobility(&self, action: &str, params: Value) -> Result<Value, ProtocolError>;
}

/// Extension point for indexing and searching all loaded `CfgVehicles` / 3DEN assets (`assets.*`).
pub trait AssetsSubsystem: Send + Sync {
    /// Dispatches an `assets.<action>` command.
    fn handle_assets(&self, action: &str, params: Value) -> Result<Value, ProtocolError>;
}

/// Extension point for capturing 3DEN camera and AI Focus Area views (`vision.*`).
pub trait VisionSubsystem: Send + Sync {
    /// Dispatches a `vision.<action>` command.
    fn handle_vision(&self, action: &str, params: Value) -> Result<Value, ProtocolError>;
}

/// Extension point for scenario preview and multiplayer playtest lifecycle control (`session.*`).
pub trait SessionSubsystem: Send + Sync {
    /// Dispatches a `session.<action>` command.
    fn handle_session(&self, action: &str, params: Value) -> Result<Value, ProtocolError>;
}
