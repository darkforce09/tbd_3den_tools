//! Versioned SQLite schema migrations (`PRAGMA user_version`) and non-destructive
//! legacy `TBD_DB.db` -> `tbd_3den_tools.db` file migration.

use rusqlite::{backup::Backup, Connection, TransactionBehavior};
use std::path::Path;
use std::time::Duration;
use tbd_protocol::{ErrorCode, ProtocolError};

/// Target `PRAGMA user_version` schema version managed by this crate.
pub const CURRENT_SCHEMA_VERSION: i32 = 1;

/// Normalizes a composition library path for storage (`\` and `~` converted to `/`,
/// duplicate slashes collapsed, leading/trailing `/` stripped).
pub fn normalize_library_path(raw: &str) -> Result<String, ProtocolError> {
    let unified: String = raw
        .chars()
        .map(|ch| if ch == '\\' || ch == '~' { '/' } else { ch })
        .collect();

    let segments: Vec<&str> = unified
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect();

    if segments.is_empty() {
        return Err(ProtocolError::new(
            ErrorCode::InvalidPath,
            "composition path must not be empty",
        ));
    }

    if segments.contains(&"..") {
        return Err(ProtocolError::new(
            ErrorCode::InvalidPath,
            "composition path must not contain '..' segments",
        ));
    }

    let normalized = segments.join("/");
    if normalized.len() > 256 {
        return Err(ProtocolError::new(
            ErrorCode::InvalidPath,
            "composition path exceeds 256 bytes",
        ));
    }

    Ok(normalized)
}

/// Copies an entire SQLite database (including any uncheckpointed WAL frames)
/// from `source_path` to `destination_path` atomically via a `.migrating` staging file,
/// verifying row and byte parity on the `filesystem` table before renaming.
pub fn atomic_sqlite_copy_verified(
    source_path: &Path,
    destination_path: &Path,
) -> Result<(), ProtocolError> {
    let staging_path = destination_path.with_extension("db.migrating");
    if staging_path.exists() {
        std::fs::remove_file(&staging_path).map_err(|e| {
            ProtocolError::new(
                ErrorCode::DatabaseError,
                format!("failed to clean stale staging file: {e}"),
            )
        })?;
    }

    {
        let src_conn = Connection::open(source_path).map_err(|e| {
            ProtocolError::new(
                ErrorCode::DatabaseError,
                format!(
                    "failed to open source database '{}': {e}",
                    source_path.display()
                ),
            )
        })?;
        src_conn
            .busy_timeout(Duration::from_millis(5000))
            .map_err(|e| ProtocolError::new(ErrorCode::DatabaseError, e.to_string()))?;

        let mut dst_conn = Connection::open(&staging_path).map_err(|e| {
            ProtocolError::new(
                ErrorCode::DatabaseError,
                format!(
                    "failed to create staging database '{}': {e}",
                    staging_path.display()
                ),
            )
        })?;

        {
            let backup = Backup::new(&src_conn, &mut dst_conn).map_err(|e| {
                ProtocolError::new(
                    ErrorCode::DatabaseError,
                    format!("failed to initialize SQLite backup: {e}"),
                )
            })?;
            backup
                .run_to_completion(256, Duration::ZERO, None)
                .map_err(|e| {
                    ProtocolError::new(
                        ErrorCode::DatabaseError,
                        format!("SQLite online backup failed: {e}"),
                    )
                })?;
        }

        let quick_check: String = dst_conn
            .query_row("PRAGMA quick_check;", [], |row| row.get(0))
            .map_err(|e| {
                ProtocolError::new(
                    ErrorCode::DatabaseError,
                    format!("staging quick_check query failed: {e}"),
                )
            })?;
        if !quick_check.eq_ignore_ascii_case("ok") {
            return Err(ProtocolError::new(
                ErrorCode::DatabaseError,
                format!("staging database failed integrity check: {quick_check}"),
            ));
        }

        if table_exists(&src_conn, "filesystem")? {
            let src_stats = filesystem_stats(&src_conn)?;
            let dst_stats = filesystem_stats(&dst_conn)?;
            if src_stats != dst_stats {
                return Err(ProtocolError::new(
                    ErrorCode::DatabaseError,
                    format!(
                        "backup verification mismatch: source={src_stats:?}, destination={dst_stats:?}"
                    ),
                ));
            }
        }
    }

    std::fs::rename(&staging_path, destination_path).map_err(|e| {
        ProtocolError::new(
            ErrorCode::DatabaseError,
            format!(
                "failed to promote staging database to '{}': {e}",
                destination_path.display()
            ),
        )
    })
}

/// Ensures `conn` (opened at `db_path`) is migrated up to [`CURRENT_SCHEMA_VERSION`].
///
/// When an existing database with user tables has `user_version < CURRENT_SCHEMA_VERSION`,
/// a verified `<db_filename>.v<user_version>.bak` safety backup is written before running
/// the transactional schema upgrade.
pub fn run_migrations(conn: &mut Connection, db_path: &Path) -> Result<i32, ProtocolError> {
    let version = read_user_version(conn)?;
    if version > CURRENT_SCHEMA_VERSION {
        return Err(ProtocolError::new(
            ErrorCode::DatabaseError,
            format!(
                "database schema version {version} is newer than supported version {CURRENT_SCHEMA_VERSION}"
            ),
        ));
    }

    let has_tables = has_any_user_table(conn)?;
    if !has_tables && version == 0 {
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| ProtocolError::new(ErrorCode::DatabaseError, e.to_string()))?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS filesystem (
                path TEXT PRIMARY KEY,
                data BLOB NOT NULL,
                size INTEGER NOT NULL,
                updated_at INTEGER
            );
            PRAGMA user_version = 1;",
        )
        .map_err(|e| ProtocolError::new(ErrorCode::DatabaseError, e.to_string()))?;
        tx.commit()
            .map_err(|e| ProtocolError::new(ErrorCode::DatabaseError, e.to_string()))?;
        return Ok(CURRENT_SCHEMA_VERSION);
    }

    if version < CURRENT_SCHEMA_VERSION {
        let backup_name = format!(
            "{}.v{version}.bak",
            db_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("tbd_3den_tools.db")
        );
        let backup_path = db_path.with_file_name(backup_name);
        if !backup_path.exists() {
            atomic_sqlite_copy_verified(db_path, &backup_path)?;
        }

        if version < 1 {
            migrate_v0_to_v1(conn)?;
        }
    }

    read_user_version(conn)
}

fn migrate_v0_to_v1(conn: &mut Connection) -> Result<(), ProtocolError> {
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|e| ProtocolError::new(ErrorCode::DatabaseError, e.to_string()))?;

    tx.execute(
        "CREATE TABLE IF NOT EXISTS filesystem (
            path TEXT PRIMARY KEY,
            data BLOB,
            size INTEGER
        )",
        [],
    )
    .map_err(|e| ProtocolError::new(ErrorCode::DatabaseError, e.to_string()))?;

    if !column_exists(&tx, "filesystem", "updated_at")? {
        tx.execute("ALTER TABLE filesystem ADD COLUMN updated_at INTEGER;", [])
            .map_err(|e| ProtocolError::new(ErrorCode::DatabaseError, e.to_string()))?;
    }

    let existing_paths: Vec<String> = {
        let mut stmt = tx
            .prepare("SELECT path FROM filesystem")
            .map_err(|e| ProtocolError::new(ErrorCode::DatabaseError, e.to_string()))?;
        let mapped = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(|e| ProtocolError::new(ErrorCode::DatabaseError, e.to_string()))?;
        mapped.collect::<Result<Vec<_>, _>>().map_err(|e| {
            ProtocolError::new(ErrorCode::DatabaseError, format!("path scan error: {e}"))
        })?
    };

    for raw_path in existing_paths {
        if let Ok(normalized) = normalize_library_path(&raw_path) {
            if normalized != raw_path {
                tx.execute(
                    "UPDATE OR IGNORE filesystem SET path = ?1 WHERE path = ?2",
                    (&normalized, &raw_path),
                )
                .map_err(|e| ProtocolError::new(ErrorCode::DatabaseError, e.to_string()))?;
            }
        }
    }

    tx.execute(
        "UPDATE filesystem SET size = LENGTH(data) WHERE size IS NULL AND data IS NOT NULL",
        [],
    )
    .map_err(|e| ProtocolError::new(ErrorCode::DatabaseError, e.to_string()))?;

    tx.execute_batch("PRAGMA user_version = 1;")
        .map_err(|e| ProtocolError::new(ErrorCode::DatabaseError, e.to_string()))?;

    tx.commit()
        .map_err(|e| ProtocolError::new(ErrorCode::DatabaseError, e.to_string()))
}

fn read_user_version(conn: &Connection) -> Result<i32, ProtocolError> {
    conn.query_row("PRAGMA user_version;", [], |row| row.get(0))
        .map_err(|e| ProtocolError::new(ErrorCode::DatabaseError, e.to_string()))
}

fn has_any_user_table(conn: &Connection) -> Result<bool, ProtocolError> {
    conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%')",
        [],
        |row| row.get(0),
    )
    .map_err(|e| ProtocolError::new(ErrorCode::DatabaseError, e.to_string()))
}

fn table_exists(conn: &Connection, table: &str) -> Result<bool, ProtocolError> {
    conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1)",
        [table],
        |row| row.get(0),
    )
    .map_err(|e| ProtocolError::new(ErrorCode::DatabaseError, e.to_string()))
}

fn column_exists(conn: &Connection, table: &str, column: &str) -> Result<bool, ProtocolError> {
    let mut stmt = conn
        .prepare(&format!("PRAGMA table_info({table});"))
        .map_err(|e| ProtocolError::new(ErrorCode::DatabaseError, e.to_string()))?;
    let names = stmt
        .query_map([], |row| row.get::<_, String>(1))
        .map_err(|e| ProtocolError::new(ErrorCode::DatabaseError, e.to_string()))?;
    for name in names {
        if name.map_err(|e| ProtocolError::new(ErrorCode::DatabaseError, e.to_string()))? == column
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn filesystem_stats(conn: &Connection) -> Result<(i64, i64), ProtocolError> {
    conn.query_row(
        "SELECT COUNT(*), COALESCE(SUM(LENGTH(data)), 0) FROM filesystem",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .map_err(|e| ProtocolError::new(ErrorCode::DatabaseError, e.to_string()))
}
