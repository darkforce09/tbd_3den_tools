//! Thread-safe SQLite store backing the global composition library (`tbd_3den_tools.db`).

use crate::composition_library::legacy_migration::{atomic_sqlite_copy_verified, run_migrations};
use crate::composition_library::library_config::{
    CANONICAL_DB_FILENAME, DbConfig, LEGACY_DB_FILENAME,
};
use crate::composition_library::library_paths::normalize_library_path;
use crate::error::{Result, StorageError};
use parking_lot::Mutex;
use rusqlite::{Connection, OptionalExtension};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tbd_protocol::messages::composition_library::{
    DbDeleteResponse, DbListResponse, DbReadResponse, DbWriteResponse,
};

struct ConnectionSlot {
    conn: Option<Connection>,
    schema_version: i32,
}

/// Thread-safe lazy-initializing SQLite composition library store.
pub struct CompositionStore {
    config: DbConfig,
    slot: Mutex<ConnectionSlot>,
}

impl CompositionStore {
    /// Creates a lazy-initializing [`CompositionStore`] with `config`.
    pub fn new(config: DbConfig) -> Self {
        Self {
            config,
            slot: Mutex::new(ConnectionSlot {
                conn: None,
                schema_version: 0,
            }),
        }
    }

    /// Returns the configured root directory containing `tbd_3den_tools.db`.
    pub fn root_dir(&self) -> &Path {
        &self.config.root_dir
    }

    /// Ensures the database is opened, migrated, and returns the active schema version.
    pub fn schema_version(&self) -> Result<i32> {
        let mut slot = self.slot.lock();
        self.ensure_open(&mut slot)?;
        Ok(slot.schema_version)
    }

    /// Lists all stored composition paths sorted lexicographically.
    pub fn list(&self) -> Result<DbListResponse> {
        let mut slot = self.slot.lock();
        self.ensure_open(&mut slot)?;
        let conn = slot.conn.as_ref().expect("connection initialized");

        let mut stmt = conn.prepare("SELECT path FROM filesystem ORDER BY path ASC")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;

        let mut paths = Vec::new();
        for row in rows {
            let raw = row?;
            paths.push(normalize_library_path(&raw).unwrap_or(raw));
        }

        Ok(DbListResponse { paths })
    }

    /// Reads the composition stored at `path`.
    pub fn read(&self, path: &str) -> Result<DbReadResponse> {
        let normalized = normalize_library_path(path)?;
        let mut slot = self.slot.lock();
        self.ensure_open(&mut slot)?;
        let conn = slot.conn.as_ref().expect("connection initialized");

        let row: Option<(Vec<u8>, Option<i64>, Option<i64>)> = conn
            .query_row(
                "SELECT data, size, updated_at FROM filesystem WHERE path = ?1",
                [&normalized],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?;

        let (bytes, stored_size, updated_at) = row.ok_or_else(|| {
            StorageError::NotFound(format!("composition '{normalized}' not found"))
        })?;

        let size = stored_size
            .and_then(|n| usize::try_from(n).ok())
            .unwrap_or(bytes.len());
        let data = String::from_utf8_lossy(&bytes).into_owned();

        Ok(DbReadResponse {
            path: normalized,
            data,
            size,
            updated_at,
        })
    }

    /// Writes `data` at `path`, enforcing path validity and storage quota limits.
    pub fn write(&self, path: &str, data: &str) -> Result<DbWriteResponse> {
        let normalized = normalize_library_path(path)?;
        let mut slot = self.slot.lock();
        self.ensure_open(&mut slot)?;

        let canonical_path = self.canonical_db_path();
        let existing_bytes: u64 = slot
            .conn
            .as_ref()
            .and_then(|c| {
                c.query_row(
                    "SELECT LENGTH(data) FROM filesystem WHERE path = ?1",
                    [&normalized],
                    |r| r.get::<_, i64>(0),
                )
                .ok()
            })
            .and_then(|n| u64::try_from(n).ok())
            .unwrap_or(0);

        let db_file_len = std::fs::metadata(&canonical_path)
            .map(|m| m.len())
            .unwrap_or(0);
        let projected = db_file_len
            .saturating_sub(existing_bytes)
            .saturating_add(data.len() as u64);
        if projected > self.config.max_db_bytes {
            return Err(StorageError::QuotaExceeded(format!(
                "database write exceeds {} MiB quota",
                self.config.max_db_bytes / (1024 * 1024)
            )));
        }

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let size = data.len();

        let conn = slot.conn.as_ref().expect("connection initialized");
        conn.execute(
            "INSERT OR REPLACE INTO filesystem (path, data, size, updated_at) VALUES (?1, ?2, ?3, ?4)",
            (&normalized, data.as_bytes(), size as i64, now),
        )
        .map_err(|e| StorageError::Database(format!("SQLite write failed: {e}")))?;

        Ok(DbWriteResponse {
            path: normalized,
            size,
        })
    }

    /// Deletes the entry at `path` if present.
    pub fn delete(&self, path: &str) -> Result<DbDeleteResponse> {
        let normalized = normalize_library_path(path)?;
        let mut slot = self.slot.lock();
        self.ensure_open(&mut slot)?;
        let conn = slot.conn.as_ref().expect("connection initialized");

        let affected = conn.execute("DELETE FROM filesystem WHERE path = ?1", [&normalized])?;
        Ok(DbDeleteResponse {
            deleted: affected > 0,
        })
    }

    fn canonical_db_path(&self) -> PathBuf {
        self.config.root_dir.join(CANONICAL_DB_FILENAME)
    }

    fn legacy_db_path(&self) -> PathBuf {
        self.config.root_dir.join(LEGACY_DB_FILENAME)
    }

    fn ensure_open(&self, slot: &mut ConnectionSlot) -> Result<()> {
        if slot.conn.is_some() {
            return Ok(());
        }

        std::fs::create_dir_all(&self.config.root_dir).map_err(|e| {
            StorageError::Database(format!(
                "failed to create database directory '{}': {e}",
                self.config.root_dir.display()
            ))
        })?;

        let canonical_path = self.canonical_db_path();
        let legacy_path = self.legacy_db_path();

        if !canonical_path.exists() && legacy_path.exists() {
            atomic_sqlite_copy_verified(&legacy_path, &canonical_path)?;
        }

        let mut conn = Connection::open(&canonical_path).map_err(|e| {
            StorageError::Database(format!(
                "failed to open database '{}': {e}",
                canonical_path.display()
            ))
        })?;

        conn.busy_timeout(Duration::from_millis(5000))?;
        conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;")?;

        let schema_version = run_migrations(&mut conn, &canonical_path)?;
        slot.schema_version = schema_version;
        slot.conn = Some(conn);
        Ok(())
    }
}
