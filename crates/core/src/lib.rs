//! Core runtime, SQLite composition store, schema migrations, chunked transfer
//! session cache, asynchronous callback bridge, loopback HTTP/MCP AI bridge,
//! map-agnostic terrain & sightline store, Meijster EDT + Lazy Theta* mobility solver,
//! and Sweet Markers (`swt_markers_a3`) briefing compiler for TBD 3den Tools.

#![deny(missing_docs)]

pub mod bridge;
pub mod callback;
pub mod chunk_store;
pub mod db;
pub mod mobility;
pub mod router;
pub mod subsystems_impl;
pub mod swt;
pub mod terrain;

pub use bridge::{handle_mcp_jsonrpc, BridgeCoordinator, LoopbackServer};
pub use callback::{CallbackBridge, EngineCallbackSink, EXTENSION_CALLBACK_NAME};
pub use chunk_store::{ChunkStore, MAX_CACHED_TRANSFERS};
pub use db::{
    DbConfig, DbManager, CANONICAL_DB_FILENAME, CURRENT_SCHEMA_VERSION, DEFAULT_MAX_DB_BYTES,
    LEGACY_DB_FILENAME,
};
pub use router::{DispatchOutcome, Runtime};
pub use terrain::WorldTerrainStore;
