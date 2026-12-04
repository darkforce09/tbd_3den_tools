//! SQLite persistence firewall for TBD 3den Tools.
//!
//! This crate is the only workspace member permitted to import `rusqlite`.
//! It manages three isolated SQLite stores:
//! - [`composition_library::CompositionStore`] (`tbd_3den_tools.db`, migrated non-destructively from `TBD_DB.db`)
//! - [`terrain_cache::WorldTileCache`] (`tbd_terrain_cache/<world>.db`)
//! - [`agent_session_cache::LogFingerprintCache`] (`tbd_agent_cache.db`)

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod agent_session_cache;
pub mod composition_library;
pub mod error;
pub mod terrain_cache;

#[cfg(test)]
mod tests;

pub use agent_session_cache::{AGENT_CACHE_FILENAME, LogFingerprintCache};
pub use composition_library::{
    CANONICAL_DB_FILENAME, CURRENT_SCHEMA_VERSION, CompositionStore, DEFAULT_MAX_DB_BYTES,
    DbConfig, LEGACY_DB_FILENAME, normalize_library_path,
};
pub use error::{Result, StorageError};
pub use terrain_cache::{TERRAIN_CACHE_SUBDIR, WorldTileCache, sanitize_world_filename};
