//! Per-world SQLite tile cache (`tbd_terrain_cache/<world>.db`) storing streamed
//! `512m x 512m` terrain tiles, road segments, and world initialization metadata
//! without touching the user's `tbd_3den_tools.db` composition library.

use crate::error::{Result, StorageError};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior};
use std::path::{Path, PathBuf};
use std::time::Duration;
use tbd_protocol::messages::terrain::{TerrainTileData, WorldInitPayload};

/// Subdirectory under `DbConfig::root_dir` holding disposable per-world terrain caches.
pub const TERRAIN_CACHE_SUBDIR: &str = "tbd_terrain_cache";

/// Sanitizes an arbitrary Arma 3 `worldName` into a safe ASCII filename stem.
pub fn sanitize_world_filename(world_name: &str) -> String {
    let mut out = String::with_capacity(world_name.len());
    for ch in world_name.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' {
            out.push(ch.to_ascii_lowercase());
        } else {
            out.push('_');
        }
    }
    if out.is_empty() {
        "unknown_world".to_string()
    } else {
        out
    }
}

/// Persistent SQLite backing store for Arma 3 per-world terrain caches.
pub struct WorldTileCache {
    cache_dir: PathBuf,
}

impl WorldTileCache {
    /// Creates a [`WorldTileCache`] rooted at `root_dir/tbd_terrain_cache`.
    pub fn new(root_dir: &Path) -> Self {
        Self {
            cache_dir: root_dir.join(TERRAIN_CACHE_SUBDIR),
        }
    }

    fn open_world(&self, world_name: &str) -> Result<Connection> {
        std::fs::create_dir_all(&self.cache_dir).map_err(|e| {
            StorageError::Database(format!("failed to create terrain cache dir: {e}"))
        })?;
        let db_path = self
            .cache_dir
            .join(format!("{}.db", sanitize_world_filename(world_name)));
        let conn = Connection::open(&db_path).map_err(|e| {
            StorageError::Database(format!(
                "failed to open terrain cache '{}': {e}",
                db_path.display()
            ))
        })?;
        conn.busy_timeout(Duration::from_millis(5000))?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             CREATE TABLE IF NOT EXISTS world_meta (
                 id INTEGER PRIMARY KEY CHECK (id = 1),
                 payload_json TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS tiles (
                 tile_x INTEGER NOT NULL,
                 tile_y INTEGER NOT NULL,
                 payload_json TEXT NOT NULL,
                 PRIMARY KEY (tile_x, tile_y)
             );",
        )?;
        Ok(conn)
    }

    /// Saves `WorldInitPayload` metadata for `payload.world_name`.
    pub fn save_world_init(&self, payload: &WorldInitPayload) -> Result<()> {
        let conn = self.open_world(&payload.world_name)?;
        let json_str = serde_json::to_string(payload)?;
        conn.execute(
            "INSERT OR REPLACE INTO world_meta (id, payload_json) VALUES (1, ?1)",
            [&json_str],
        )?;
        Ok(())
    }

    /// Loads previously cached `WorldInitPayload` metadata for `world_name`, if present.
    pub fn load_world_init(&self, world_name: &str) -> Result<Option<WorldInitPayload>> {
        let db_path = self
            .cache_dir
            .join(format!("{}.db", sanitize_world_filename(world_name)));
        if !db_path.exists() {
            return Ok(None);
        }
        let conn = self.open_world(world_name)?;
        let raw: Option<String> = conn
            .query_row(
                "SELECT payload_json FROM world_meta WHERE id = 1",
                [],
                |r| r.get(0),
            )
            .optional()?;
        match raw {
            Some(s) => Ok(Some(serde_json::from_str(&s)?)),
            None => Ok(None),
        }
    }

    /// Persists a batch of [`TerrainTileData`] tiles into the world's SQLite cache.
    pub fn save_tiles(&self, world_name: &str, tiles: &[TerrainTileData]) -> Result<()> {
        if tiles.is_empty() {
            return Ok(());
        }
        let mut conn = self.open_world(world_name)?;
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        {
            let mut stmt = tx.prepare(
                "INSERT OR REPLACE INTO tiles (tile_x, tile_y, payload_json) VALUES (?1, ?2, ?3)",
            )?;
            for tile in tiles {
                let json_str = serde_json::to_string(tile)?;
                stmt.execute((tile.tile_x, tile.tile_y, &json_str))?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Loads all persisted [`TerrainTileData`] tiles for `world_name`.
    pub fn load_all_tiles(&self, world_name: &str) -> Result<Vec<TerrainTileData>> {
        let db_path = self
            .cache_dir
            .join(format!("{}.db", sanitize_world_filename(world_name)));
        if !db_path.exists() {
            return Ok(Vec::new());
        }
        let conn = self.open_world(world_name)?;
        let mut stmt = conn.prepare("SELECT payload_json FROM tiles")?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        let mut out = Vec::new();
        for row in rows {
            let s = row?;
            if let Ok(tile) = serde_json::from_str::<TerrainTileData>(&s) {
                out.push(tile);
            }
        }
        Ok(out)
    }
}
