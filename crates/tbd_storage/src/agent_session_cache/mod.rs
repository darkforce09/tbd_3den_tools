//! Disposable SQLite fingerprint cache (`tbd_agent_cache.db`) accelerating
//! machine-wide local agent session log scanning.

pub mod log_fingerprint_cache;

pub use log_fingerprint_cache::{AGENT_CACHE_FILENAME, LogFingerprintCache};
