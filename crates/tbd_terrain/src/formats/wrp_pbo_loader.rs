//! Top-level loader decoding an unencrypted Arma 3 `.wrp` or `.pbo` terrain file.

use crate::error::{Result, TerrainError};
use crate::formats::oprw_decoder::parse_oprw_bytes;
use crate::formats::pbo_archive::parse_pbo_entries;
use crate::formats::roads_shapefile::parse_roads_shapefile;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use tbd_protocol::messages::terrain::{RoadSegment, StaticObstacle};

/// Bulk terrain dataset decoded from an unencrypted `.wrp` or `.pbo` file.
#[derive(Debug, Clone)]
pub struct ImportedWrpData {
    /// Square world extent in meters.
    pub world_size_m: f64,
    /// Heightmap vertex count per axis.
    pub grid_dim: usize,
    /// Spacing in meters between heightmap vertices (`world_size_m / grid_dim`).
    pub cell_m: f64,
    /// Row-major (`iy * grid_dim + ix`) elevation array in meters ASL.
    pub elevations: Vec<f32>,
    /// Extracted static 3D terrain objects.
    pub obstacles: Vec<StaticObstacle>,
    /// Extracted road segments from `roads.shp` when present inside a `.pbo`.
    pub roads: Vec<RoadSegment>,
}

/// Imports an unencrypted `.wrp` file or a `.pbo` archive containing a `.wrp` (and optional `roads.shp`).
pub fn read_wrp_or_pbo(path: &Path) -> Result<ImportedWrpData> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    if ext == "ebo" {
        return Err(TerrainError::InvalidInput(
            "encrypted .ebo archives cannot be read offline; open the map in 3DEN to stream terrain tiles live"
                .to_string(),
        ));
    }

    let mut file = File::open(path)
        .map_err(|e| TerrainError::NotFound(format!("failed to open '{}': {e}", path.display())))?;

    if ext == "pbo" {
        let entries = parse_pbo_entries(&mut file)?;
        let wrp_entry = entries
            .iter()
            .find(|(name, _, _)| name.to_ascii_lowercase().ends_with(".wrp"))
            .cloned()
            .ok_or_else(|| {
                TerrainError::NotFound(format!("no .wrp entry found inside '{}'", path.display()))
            })?;
        let mut wrp_bytes = vec![0_u8; wrp_entry.2];
        file.seek(SeekFrom::Start(wrp_entry.1 as u64))
            .and_then(|_| file.read_exact(&mut wrp_bytes))
            .map_err(|e| TerrainError::Io(e.to_string()))?;

        let mut imported = parse_oprw_bytes(&wrp_bytes)?;

        if let Some((_, shp_off, shp_len)) = entries.iter().find(|(n, _, _)| {
            let low = n.to_ascii_lowercase().replace('/', "\\");
            low.ends_with("roads\\roads.shp") || low.ends_with("roads.shp")
        }) {
            let mut shp_bytes = vec![0_u8; *shp_len];
            if file
                .seek(SeekFrom::Start(*shp_off as u64))
                .and_then(|_| file.read_exact(&mut shp_bytes))
                .is_ok()
            {
                let dbf_bytes = entries
                    .iter()
                    .find(|(n, _, _)| {
                        let low = n.to_ascii_lowercase().replace('/', "\\");
                        low.ends_with("roads\\roads.dbf") || low.ends_with("roads.dbf")
                    })
                    .and_then(|(_, doff, dlen)| {
                        let mut dbuf = vec![0_u8; *dlen];
                        file.seek(SeekFrom::Start(*doff as u64)).ok()?;
                        file.read_exact(&mut dbuf).ok()?;
                        Some(dbuf)
                    })
                    .unwrap_or_default();

                imported.roads = parse_roads_shapefile(&shp_bytes, &dbf_bytes, &imported);
            }
        }

        Ok(imported)
    } else {
        let mut wrp_bytes = Vec::new();
        file.read_to_end(&mut wrp_bytes)
            .map_err(|e| TerrainError::Io(e.to_string()))?;
        parse_oprw_bytes(&wrp_bytes)
    }
}
