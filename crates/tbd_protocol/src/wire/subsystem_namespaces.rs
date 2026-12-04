//! Canonical `<subsystem>.<action>` namespace constants for TBD 3den Tools.

/// Core lifecycle & health subsystem namespace (`core.*`).
pub const SUBSYSTEM_CORE: &str = "core";
/// Chunked payload retrieval subsystem namespace (`chunk.*`).
pub const SUBSYSTEM_CHUNK: &str = "chunk";
/// Persistent SQLite composition library subsystem namespace (`db.*`).
pub const SUBSYSTEM_DB: &str = "db";
/// Bidirectional SQF <-> Rust AI Bridge coordination subsystem namespace (`ai_bridge.*`).
pub const SUBSYSTEM_AI_BRIDGE: &str = "ai_bridge";
/// Direct ACP agent host and computer-wide session discovery namespace (`agents.*`).
pub const SUBSYSTEM_AGENTS: &str = "agents";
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
/// Live Arma 3 UI display/control inspection and interaction namespace (`ui.*`).
pub const SUBSYSTEM_UI: &str = "ui";
/// Deterministic multiplayer lobby inspection, slotting, and continue namespace (`lobby.*`).
pub const SUBSYSTEM_LOBBY: &str = "lobby";
/// Deterministic main menu, server browser, and pause menu namespace (`menu.*`).
pub const SUBSYSTEM_MENU: &str = "menu";
/// Video, audio, game, key binding, and CBA Addon Options namespace (`settings.*`).
pub const SUBSYSTEM_SETTINGS: &str = "settings";
/// Structured `Cfg3DEN` mission and entity attribute namespace (`attributes.*`).
pub const SUBSYSTEM_ATTRIBUTES: &str = "attributes";
/// External mod AI tools registered through `CfgTBDTools` or the runtime SDK (`ext.*`).
pub const SUBSYSTEM_EXT: &str = "ext";

/// AI Bridge and tactical planning subsystem namespaces that return
/// [`crate::wire::ErrorCode::SubsystemUnavailable`] when the runtime is started in DB-only mode.
pub const RESERVED_AI_SUBSYSTEMS: &[&str] = &[
    SUBSYSTEM_AGENTS,
    SUBSYSTEM_AI_BRIDGE,
    SUBSYSTEM_EDITOR,
    SUBSYSTEM_TERRAIN,
    SUBSYSTEM_MOBILITY,
    SUBSYSTEM_ASSETS,
    SUBSYSTEM_VISION,
    SUBSYSTEM_SESSION,
    SUBSYSTEM_UI,
    SUBSYSTEM_LOBBY,
    SUBSYSTEM_MENU,
    SUBSYSTEM_SETTINGS,
    SUBSYSTEM_ATTRIBUTES,
    SUBSYSTEM_EXT,
];
