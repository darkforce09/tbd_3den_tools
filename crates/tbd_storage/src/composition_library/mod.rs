//! Persistent SQLite composition library (`tbd_3den_tools.db`), non-destructive
//! `TBD_DB.db` migration, verified backups, and path normalization.

pub mod composition_store;
pub mod legacy_migration;
pub mod library_config;
pub mod library_paths;

pub use composition_store::CompositionStore;
pub use legacy_migration::{CURRENT_SCHEMA_VERSION, atomic_sqlite_copy_verified, run_migrations};
pub use library_config::{
    CANONICAL_DB_FILENAME, DEFAULT_MAX_DB_BYTES, DbConfig, LEGACY_DB_FILENAME,
};
pub use library_paths::normalize_library_path;
