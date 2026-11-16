//! SQLite connection management, auto-migration, and `db.*` subsystem implementation.

pub mod migrations;

pub use migrations::CURRENT_SCHEMA_VERSION;
use migrations::{atomic_sqlite_copy_verified, normalize_library_path, run_migrations};
use parking_lot::Mutex;
use rusqlite::{Connection, OptionalExtension};
use serde_json::Value;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tbd_protocol::subsystems::db::{
    DbDeleteRequest, DbDeleteResponse, DbListResponse, DbReadRequest, DbReadResponse,
    DbWriteRequest, DbWriteResponse,
};
use tbd_protocol::subsystems::SUBSYSTEM_DB;
use tbd_protocol::{ErrorCode, ProtocolError, SubsystemHandler};

/// Canonical SQLite filename used by TBD 3den Tools.
pub const CANONICAL_DB_FILENAME: &str = "tbd_3den_tools.db";

/// Pre-standardization SQLite filename automatically migrated on first startup.
pub const LEGACY_DB_FILENAME: &str = "TBD_DB.db";

/// Default maximum database size quota (1024 MiB).
pub const DEFAULT_MAX_DB_BYTES: u64 = 1024 * 1024 * 1024;

/// Configuration for [`DbManager`].
#[derive(Debug, Clone)]
pub struct DbConfig {
    /// Directory containing `tbd_3den_tools.db` (and optional `TBD_DB.db` to migrate).
    pub root_dir: PathBuf,
    /// Maximum allowed database byte footprint before writes return [`ErrorCode::QuotaExceeded`].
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

struct DbState {
    conn: Option<Connection>,
    schema_version: i32,
}

/// Thread-safe SQLite manager implementing the `db.*` composition library subsystem.
pub struct DbManager {
    config: DbConfig,
    state: Mutex<DbState>,
}

impl DbManager {
    /// Creates a lazy-initializing [`DbManager`] with `config`.
    pub fn new(config: DbConfig) -> Self {
        Self {
            config,
            state: Mutex::new(DbState {
                conn: None,
                schema_version: 0,
            }),
        }
    }

    /// Ensures the database is opened, migrated, and returns the active schema version.
    pub fn schema_version(&self) -> Result<i32, ProtocolError> {
        let mut state = self.state.lock();
        self.ensure_open(&mut state)?;
        Ok(state.schema_version)
    }

    /// Lists all stored composition paths sorted lexicographically.
    pub fn list(&self) -> Result<DbListResponse, ProtocolError> {
        let mut state = self.state.lock();
        self.ensure_open(&mut state)?;
        let conn = state.conn.as_ref().expect("connection initialized");

        let mut stmt = conn
            .prepare("SELECT path FROM filesystem ORDER BY path ASC")
            .map_err(|e| ProtocolError::new(ErrorCode::DatabaseError, e.to_string()))?;
        let rows = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(|e| ProtocolError::new(ErrorCode::DatabaseError, e.to_string()))?;

        let mut paths = Vec::new();
        for row in rows {
            let raw =
                row.map_err(|e| ProtocolError::new(ErrorCode::DatabaseError, e.to_string()))?;
            paths.push(normalize_library_path(&raw).unwrap_or(raw));
        }

        Ok(DbListResponse { paths })
    }

    /// Reads the composition stored at `path`.
    pub fn read(&self, path: &str) -> Result<DbReadResponse, ProtocolError> {
        let normalized = normalize_library_path(path)?;
        let mut state = self.state.lock();
        self.ensure_open(&mut state)?;
        let conn = state.conn.as_ref().expect("connection initialized");

        let row: Option<(Vec<u8>, Option<i64>, Option<i64>)> = conn
            .query_row(
                "SELECT data, size, updated_at FROM filesystem WHERE path = ?1",
                [&normalized],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()
            .map_err(|e| ProtocolError::new(ErrorCode::DatabaseError, e.to_string()))?;

        let (bytes, stored_size, updated_at) = row.ok_or_else(|| {
            ProtocolError::new(
                ErrorCode::NotFound,
                format!("composition '{normalized}' not found"),
            )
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
    pub fn write(&self, path: &str, data: &str) -> Result<DbWriteResponse, ProtocolError> {
        let normalized = normalize_library_path(path)?;
        let mut state = self.state.lock();
        self.ensure_open(&mut state)?;

        let canonical_path = self.canonical_db_path();
        let existing_bytes: u64 = state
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
            return Err(ProtocolError::new(
                ErrorCode::QuotaExceeded,
                format!(
                    "database write exceeds {} MiB quota",
                    self.config.max_db_bytes / (1024 * 1024)
                ),
            ));
        }

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let size = data.len();

        let conn = state.conn.as_ref().expect("connection initialized");
        conn.execute(
            "INSERT OR REPLACE INTO filesystem (path, data, size, updated_at) VALUES (?1, ?2, ?3, ?4)",
            (&normalized, data.as_bytes(), size as i64, now),
        )
        .map_err(|e| ProtocolError::new(ErrorCode::DatabaseError, format!("SQLite write failed: {e}")))?;

        Ok(DbWriteResponse {
            path: normalized,
            size,
        })
    }

    /// Deletes the entry at `path` if present.
    pub fn delete(&self, path: &str) -> Result<DbDeleteResponse, ProtocolError> {
        let normalized = normalize_library_path(path)?;
        let mut state = self.state.lock();
        self.ensure_open(&mut state)?;
        let conn = state.conn.as_ref().expect("connection initialized");

        let affected = conn
            .execute("DELETE FROM filesystem WHERE path = ?1", [&normalized])
            .map_err(|e| ProtocolError::new(ErrorCode::DatabaseError, e.to_string()))?;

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

    fn ensure_open(&self, state: &mut DbState) -> Result<(), ProtocolError> {
        if state.conn.is_some() {
            return Ok(());
        }

        std::fs::create_dir_all(&self.config.root_dir).map_err(|e| {
            ProtocolError::new(
                ErrorCode::DatabaseError,
                format!(
                    "failed to create database directory '{}': {e}",
                    self.config.root_dir.display()
                ),
            )
        })?;

        let canonical_path = self.canonical_db_path();
        let legacy_path = self.legacy_db_path();

        if !canonical_path.exists() && legacy_path.exists() {
            atomic_sqlite_copy_verified(&legacy_path, &canonical_path)?;
        }

        let mut conn = Connection::open(&canonical_path).map_err(|e| {
            ProtocolError::new(
                ErrorCode::DatabaseError,
                format!(
                    "failed to open database '{}': {e}",
                    canonical_path.display()
                ),
            )
        })?;

        conn.busy_timeout(Duration::from_millis(5000))
            .map_err(|e| ProtocolError::new(ErrorCode::DatabaseError, e.to_string()))?;
        conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;")
            .map_err(|e| ProtocolError::new(ErrorCode::DatabaseError, e.to_string()))?;

        let schema_version = run_migrations(&mut conn, &canonical_path)?;
        state.schema_version = schema_version;
        state.conn = Some(conn);
        Ok(())
    }
}

impl SubsystemHandler for DbManager {
    fn namespace(&self) -> &'static str {
        SUBSYSTEM_DB
    }

    fn dispatch(&self, action: &str, params: Value) -> Result<Value, ProtocolError> {
        match action {
            "list" => {
                let res = self.list()?;
                serde_json::to_value(res)
                    .map_err(|e| ProtocolError::new(ErrorCode::InternalError, e.to_string()))
            }
            "read" => {
                let req: DbReadRequest = serde_json::from_value(params).map_err(|e| {
                    ProtocolError::new(ErrorCode::InvalidArguments, format!("db.read params: {e}"))
                })?;
                let res = self.read(&req.path)?;
                serde_json::to_value(res)
                    .map_err(|e| ProtocolError::new(ErrorCode::InternalError, e.to_string()))
            }
            "write" => {
                let req: DbWriteRequest = serde_json::from_value(params).map_err(|e| {
                    ProtocolError::new(ErrorCode::InvalidArguments, format!("db.write params: {e}"))
                })?;
                let res = self.write(&req.path, &req.data)?;
                serde_json::to_value(res)
                    .map_err(|e| ProtocolError::new(ErrorCode::InternalError, e.to_string()))
            }
            "delete" => {
                let req: DbDeleteRequest = serde_json::from_value(params).map_err(|e| {
                    ProtocolError::new(
                        ErrorCode::InvalidArguments,
                        format!("db.delete params: {e}"),
                    )
                })?;
                let res = self.delete(&req.path)?;
                serde_json::to_value(res)
                    .map_err(|e| ProtocolError::new(ErrorCode::InternalError, e.to_string()))
            }
            other => Err(ProtocolError::new(
                ErrorCode::UnknownAction,
                format!("unknown db action '{other}'"),
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(1);

    struct TestDir {
        path: PathBuf,
    }

    impl TestDir {
        fn new(label: &str) -> Self {
            let id = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
            let pid = std::process::id();
            let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../target/test-runs")
                .join(format!("{label}_{pid}_{id}"));
            if path.exists() {
                let _ = std::fs::remove_dir_all(&path);
            }
            std::fs::create_dir_all(&path).expect("create test dir inside target/");
            Self { path }
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }

    #[test]
    fn migrates_v3_legacy_tbd_db_with_wal_and_preserves_original_file() {
        let dir = TestDir::new("legacy_v3_migration");
        let legacy_path = dir.path.join(LEGACY_DB_FILENAME);

        let v2_comp = r#"["TBD_V2",["Darkforce","2026-10-11","2 Objects"],[["Land_HBarrier_5_F","\A3\Structures_F\Mil\Fortifications\HBarrier_5_F.p3d","[1000.0000,2000.0000,0.0000]",90,[[1,0,0],[0,0,1]],[],1,false,false,true,[0,0,90],"Object",[]]]]"#;
        let unversioned_comp = r#"[["B_MRAP_01_F","","[500,600,0]",0,[[0,1,0],[0,0,1]],[],1,false,false,true,[0,0,0],"Object",[]]]"#;

        // Build an exact v3.0.0 TBD_DB.db in WAL mode (leaving WAL active on close/open).
        let legacy_conn = Connection::open(&legacy_path).unwrap();
        legacy_conn
            .execute_batch(
                "PRAGMA journal_mode = WAL;
                 PRAGMA synchronous = NORMAL;
                 CREATE TABLE filesystem (
                     path TEXT PRIMARY KEY,
                     data BLOB,
                     size INTEGER
                 );",
            )
            .unwrap();
        legacy_conn
            .execute(
                "INSERT INTO filesystem (path, data, size) VALUES (?1, ?2, ?3)",
                ("Bases/FOB_Alpha", v2_comp.as_bytes(), v2_comp.len() as i64),
            )
            .unwrap();
        legacy_conn
            .execute(
                "INSERT INTO filesystem (path, data, size) VALUES (?1, ?2, ?3)",
                (
                    "Convoy~ Patrol_1",
                    unversioned_comp.as_bytes(),
                    unversioned_comp.len() as i64,
                ),
            )
            .unwrap();
        legacy_conn
            .execute(
                "INSERT INTO filesystem (path, data, size) VALUES (?1, ?2, ?3)",
                ("EmptyFolder\\(Empty)", b"FOLDER".as_slice(), 6_i64),
            )
            .unwrap();
        // Keep `legacy_conn` open during migration to prove uncheckpointed WAL frames are captured.
        let manager = DbManager::new(DbConfig {
            root_dir: dir.path.clone(),
            max_db_bytes: DEFAULT_MAX_DB_BYTES,
        });

        assert_eq!(manager.schema_version().unwrap(), CURRENT_SCHEMA_VERSION);
        drop(legacy_conn);

        // Verify original TBD_DB.db remains intact at v0 with its original schema and un-normalized keys.
        assert!(legacy_path.exists());
        {
            let verify_legacy = Connection::open(&legacy_path).unwrap();
            let legacy_ver: i32 = verify_legacy
                .query_row("PRAGMA user_version;", [], |r| r.get(0))
                .unwrap();
            assert_eq!(legacy_ver, 0);
            let mut legacy_stmt = verify_legacy
                .prepare("SELECT path FROM filesystem ORDER BY path ASC")
                .unwrap();
            let legacy_keys: Vec<String> = legacy_stmt
                .query_map([], |r| r.get(0))
                .unwrap()
                .map(Result::unwrap)
                .collect();
            assert_eq!(
                legacy_keys,
                vec![
                    "Bases/FOB_Alpha".to_string(),
                    "Convoy~ Patrol_1".to_string(),
                    "EmptyFolder\\(Empty)".to_string(),
                ]
            );
        }

        assert!(dir.path.join(CANONICAL_DB_FILENAME).exists());
        assert!(dir.path.join("tbd_3den_tools.db.v0.bak").exists());

        // Verify all 3 entries migrated with exact payload fidelity and normalized `/` paths.
        let listed = manager.list().unwrap();
        assert_eq!(
            listed.paths,
            vec![
                "Bases/FOB_Alpha".to_string(),
                "Convoy/ Patrol_1".to_string(),
                "EmptyFolder/(Empty)".to_string(),
            ]
        );

        let read_v2 = manager.read("Bases/FOB_Alpha").unwrap();
        assert_eq!(read_v2.data, v2_comp);
        assert_eq!(read_v2.size, v2_comp.len());

        let read_tilde = manager.read("Convoy~ Patrol_1").unwrap();
        assert_eq!(read_tilde.path, "Convoy/ Patrol_1");
        assert_eq!(read_tilde.data, unversioned_comp);

        let read_folder = manager.read("EmptyFolder/(Empty)").unwrap();
        assert_eq!(read_folder.data, "FOLDER");

        // Verify new writes and deletes operate cleanly on the migrated database.
        manager.write("Bases/FOB_Bravo", v2_comp).unwrap();
        assert_eq!(manager.list().unwrap().paths.len(), 4);
        assert!(manager.delete("Bases/FOB_Bravo").unwrap().deleted);
        assert_eq!(manager.list().unwrap().paths.len(), 3);
    }

    #[test]
    fn creates_pre_migration_backup_when_upgrading_v0_canonical_db_in_place() {
        let dir = TestDir::new("inplace_v0_backup");
        let canonical = dir.path.join(CANONICAL_DB_FILENAME);

        {
            let conn = Connection::open(&canonical).unwrap();
            conn.execute_batch(
                "CREATE TABLE filesystem (path TEXT PRIMARY KEY, data BLOB, size INTEGER);",
            )
            .unwrap();
            conn.execute(
                "INSERT INTO filesystem (path, data, size) VALUES ('Test/Item', X'5B5D', 2)",
                [],
            )
            .unwrap();
        }

        let manager = DbManager::new(DbConfig {
            root_dir: dir.path.clone(),
            max_db_bytes: DEFAULT_MAX_DB_BYTES,
        });
        assert_eq!(manager.schema_version().unwrap(), 1);

        let bak_path = dir.path.join("tbd_3den_tools.db.v0.bak");
        assert!(bak_path.exists());
        let bak_conn = Connection::open(&bak_path).unwrap();
        let bak_ver: i32 = bak_conn
            .query_row("PRAGMA user_version;", [], |r| r.get(0))
            .unwrap();
        assert_eq!(bak_ver, 0);
        let bak_data: Vec<u8> = bak_conn
            .query_row(
                "SELECT data FROM filesystem WHERE path = 'Test/Item'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(bak_data, b"[]");
    }

    #[test]
    fn enforces_quota_and_path_validation() {
        let dir = TestDir::new("quota_and_validation");
        let manager = DbManager::new(DbConfig {
            root_dir: dir.path.clone(),
            max_db_bytes: 512,
        });

        assert_eq!(
            manager.write("", "[]").unwrap_err().code,
            ErrorCode::InvalidPath
        );
        assert_eq!(
            manager.write("a/../b", "[]").unwrap_err().code,
            ErrorCode::InvalidPath
        );
        assert_eq!(
            manager.write("TooBig", &"x".repeat(1024)).unwrap_err().code,
            ErrorCode::QuotaExceeded
        );
    }
}
