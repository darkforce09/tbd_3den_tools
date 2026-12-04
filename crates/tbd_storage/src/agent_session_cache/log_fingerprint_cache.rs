//! Fingerprint-keyed SQLite cache (`tbd_agent_cache.db`) for local agent session logs.
//!
//! Avoids re-parsing unmodified `.jsonl` / `.json` session files when scanning the
//! computer for existing Claude Code, Gemini CLI, and Codex sessions.

use crate::error::{Result, StorageError};
use parking_lot::Mutex;
use rusqlite::{Connection, OptionalExtension, TransactionBehavior};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Disposable SQLite cache filename storing agent log scan fingerprints and JSON summaries.
pub const AGENT_CACHE_FILENAME: &str = "tbd_agent_cache.db";

/// Thread-safe disposable fingerprint cache backed by `tbd_agent_cache.db`.
pub struct LogFingerprintCache {
    db_path: PathBuf,
    conn: Mutex<Option<Connection>>,
}

impl LogFingerprintCache {
    /// Creates a lazy-initializing [`LogFingerprintCache`] under `root_dir/tbd_agent_cache.db`.
    pub fn new(root_dir: &Path) -> Self {
        Self {
            db_path: root_dir.join(AGENT_CACHE_FILENAME),
            conn: Mutex::new(None),
        }
    }

    /// Reads cached JSON summary blobs for `keys` whose stored `fingerprint` still matches.
    pub fn get_matching(&self, keys: &[(String, String)]) -> Result<HashMap<String, String>> {
        if keys.is_empty() {
            return Ok(HashMap::new());
        }
        let mut guard = self.conn.lock();
        self.ensure_open(&mut guard)?;
        let conn = guard.as_ref().expect("agent cache connection initialized");

        let mut stmt =
            conn.prepare("SELECT fingerprint, payload_json FROM log_cache WHERE cache_key = ?1")?;
        let mut out = HashMap::new();
        for (key, expected_fp) in keys {
            let row: Option<(String, String)> = stmt
                .query_row([key], |r| Ok((r.get(0)?, r.get(1)?)))
                .optional()?;
            if let Some((fp, payload)) = row
                && &fp == expected_fp
            {
                out.insert(key.clone(), payload);
            }
        }
        Ok(out)
    }

    /// Persists a batch of `(cache_key, fingerprint, payload_json)` records transactionally.
    pub fn put_batch(&self, entries: &[(String, String, String)]) -> Result<()> {
        if entries.is_empty() {
            return Ok(());
        }
        let mut guard = self.conn.lock();
        self.ensure_open(&mut guard)?;
        let conn = guard.as_mut().expect("agent cache connection initialized");

        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        {
            let mut stmt = tx.prepare(
                "INSERT OR REPLACE INTO log_cache (cache_key, fingerprint, payload_json) VALUES (?1, ?2, ?3)",
            )?;
            for (key, fp, payload) in entries {
                stmt.execute((key, fp, payload))?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    fn ensure_open(&self, guard: &mut Option<Connection>) -> Result<()> {
        if guard.is_some() {
            return Ok(());
        }
        if let Some(parent) = self.db_path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| {
                StorageError::Database(format!("failed to create agent cache dir: {e}"))
            })?;
        }
        let conn = Connection::open(&self.db_path).map_err(|e| {
            StorageError::Database(format!(
                "failed to open agent cache '{}': {e}",
                self.db_path.display()
            ))
        })?;
        conn.busy_timeout(Duration::from_millis(5000))?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             CREATE TABLE IF NOT EXISTS log_cache (
                 cache_key TEXT PRIMARY KEY,
                 fingerprint TEXT NOT NULL,
                 payload_json TEXT NOT NULL
             );",
        )?;
        *guard = Some(conn);
        Ok(())
    }
}
