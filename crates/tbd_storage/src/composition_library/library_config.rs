//! Configuration and canonical filenames for [`super::CompositionStore`].

use std::path::PathBuf;

/// Canonical SQLite filename used by TBD 3den Tools.
pub const CANONICAL_DB_FILENAME: &str = "tbd_3den_tools.db";

/// Pre-standardization SQLite filename automatically migrated on first startup.
pub const LEGACY_DB_FILENAME: &str = "TBD_DB.db";

/// Default maximum database size quota (1024 MiB).
pub const DEFAULT_MAX_DB_BYTES: u64 = 1024 * 1024 * 1024;

/// Configuration for [`super::CompositionStore`].
#[derive(Debug, Clone)]
pub struct DbConfig {
    /// Directory containing `tbd_3den_tools.db` (and optional `TBD_DB.db` to migrate).
    pub root_dir: PathBuf,
    /// Maximum allowed database byte footprint before writes return quota errors.
    pub max_db_bytes: u64,
}

impl Default for DbConfig {
    fn default() -> Self {
        Self {
            root_dir: PathBuf::from("."),
            max_db_bytes: DEFAULT_MAX_DB_BYTES,
        }
    }
}
