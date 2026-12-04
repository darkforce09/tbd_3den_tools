//! Binarized Arma 3 `OPRW` (`.wrp`) heightmap and static object stream decoder.

use crate::error::{Result, TerrainError};
use crate::formats::lzo1x_decompressor::lzo1x_decompress_safe;
use crate::formats::model_classifier::classify_model_path;
use crate::formats::wrp_pbo_loader::ImportedWrpData;
use tbd_protocol::messages::terrain::{ObstacleCategory, StaticObstacle};

/// Decodes a binarized `OPRW` `.wrp` byte buffer into elevations and static 3D obstacles.
pub(crate) fn parse_oprw_bytes(buf: &[u8]) -> Result<ImportedWrpData> {
    if buf.len() < 64 || &buf[0..4] != b"OPRW" {
        return Err(TerrainError::InvalidInput(
            "file does not start with 'OPRW' binarized WRP header".to_string(),
        ));
    }

    let (grid_dim, cell_m_hint) = detect_oprw_header_dims(buf);
    let candidate_dims: Vec<usize> = if grid_dim > 0 {
        vec![grid_dim]
    } else {
        vec![4096, 2048, 1024, 8192, 512]
    };

    let mut elevations: Vec<f32> = Vec::new();
    let mut resolved_dim = 0_usize;
    let mut elev_end = 0_usize;

    for &dim in &candidate_dims {
        let expected_bytes = dim * dim * 4;
        let mut raw_out = vec![0_u8; expected_bytes + 64];
        let search_limit = buf.len().min(40_000_000);
        for i in 16..search_limit.saturating_sub(16) {
            if buf[i] == 0x11
                && buf[i + 1] == 0x00
                && buf[i + 2] == 0x00
                && let Ok((olen, iused)) = lzo1x_decompress_safe(&buf[i + 3..], &mut raw_out)
                && olen == expected_bytes
            {
                elevations = raw_out[..expected_bytes]
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .copied()
                    .map(f32::from_le_bytes)
                    .collect();
                resolved_dim = dim;
                elev_end = i + 3 + iused;
                break;
            }
        }
        if resolved_dim > 0 {
            break;
        }
    }

    if resolved_dim == 0 {
        return Err(TerrainError::InvalidInput(
            "could not locate valid LZO1X elevation grid in OPRW stream".to_string(),
        ));
    }

    let mut cell_m = if cell_m_hint > 0.25 && cell_m_hint < 200.0 {
        cell_m_hint
    } else {
        4.0
    };
    let mut world_size_m = (resolved_dim as f64) * cell_m;

    let mut obstacles = Vec::new();
    let mut cur = elev_end;
    if cur + 4 <= buf.len() {
        let n_rvmats = read_u32_le(buf, cur) as usize;
        cur += 4;
        for _ in 0..n_rvmats {
            if cur >= buf.len() {
                break;
            }
            while cur < buf.len() && buf[cur] != 0 {
                cur += 1;
            }
            cur = (cur + 2).min(buf.len());
        }

        if cur + 4 <= buf.len() {
            let n_models = (read_u32_le(buf, cur) as usize).min(200_000);
            cur += 4;
            let mut models = Vec::with_capacity(n_models);
            for _ in 0..n_models {
                if cur >= buf.len() {
                    break;
                }
                let s_end = buf[cur..]
                    .iter()
                    .position(|&b| b == 0)
                    .map(|p| cur + p)
                    .unwrap_or(buf.len());
                let mpath = String::from_utf8_lossy(&buf[cur..s_end]).into_owned();
                models.push(classify_model_path(&mpath));
                cur = (s_end + 1).min(buf.len());
            }

            if cur + 4 <= buf.len() {
                let n_classed = (read_u32_le(buf, cur) as usize).min(200_000);
                cur += 4;
                for _ in 0..n_classed {
                    if cur >= buf.len() {
                        break;
                    }
                    let c_end = buf[cur..]
                        .iter()
                        .position(|&b| b == 0)
                        .map(|p| cur + p)
                        .unwrap_or(buf.len());
                    cur = (c_end + 1).min(buf.len());
                    let m_end = buf[cur..]
                        .iter()
                        .position(|&b| b == 0)
                        .map(|p| cur + p)
                        .unwrap_or(buf.len());
                    cur = (m_end + 1 + 16).min(buf.len());
                }
            }

            if !models.is_empty() {
                let mut max_coord = 0.0_f64;
                let mut obj_start = None;
                for i in cur..buf.len().saturating_sub(60 * 8) {
                    let mut ok8 = true;
                    for k in 0..8 {
                        let base = i + k * 60;
                        let mid = read_u32_le(buf, base + 4) as usize;
                        let flag = read_u32_le(buf, base + 56);
                        let x = read_f32_le(buf, base + 8 + 9 * 4);
                        let z = read_f32_le(buf, base + 8 + 10 * 4);
                        let y = read_f32_le(buf, base + 8 + 11 * 4);
                        if flag != 2
                            || mid >= models.len()
                            || !x.is_finite()
                            || !y.is_finite()
                            || !z.is_finite()
                            || !(-5000.0..=100_000.0).contains(&x)
                            || !(-5000.0..=100_000.0).contains(&y)
                            || !(-1000.0..=6000.0).contains(&z)
                        {
                            ok8 = false;
                            break;
                        }
                    }
                    if ok8 {
                        obj_start = Some(i);
                        break;
                    }
                }

                if let Some(start) = obj_start {
                    let mut pos = start;
                    while pos + 60 <= buf.len() {
                        let obj_id = read_u32_le(buf, pos) as u64;
                        let mid = read_u32_le(buf, pos + 4) as usize;
                        let flag = read_u32_le(buf, pos + 56);
                        if flag != 2 || mid >= models.len() {
                            break;
                        }
                        let m0 = read_f32_le(buf, pos + 8);
                        let m1 = read_f32_le(buf, pos + 12);
                        let m2 = read_f32_le(buf, pos + 16);
                        let m6 = read_f32_le(buf, pos + 32);
                        let m8 = read_f32_le(buf, pos + 40);
                        let x = read_f32_le(buf, pos + 44) as f64;
                        let z = read_f32_le(buf, pos + 48) as f64;
                        let y = read_f32_le(buf, pos + 52) as f64;
                        pos += 60;

                        if x > max_coord && x < 100_000.0 {
                            max_coord = x;
                        }
                        if y > max_coord && y < 100_000.0 {
                            max_coord = y;
                        }

                        let tmpl = &models[mid];
                        if tmpl.category == ObstacleCategory::Other {
                            continue;
                        }
                        let mut scale =
                            ((m0 * m0 + m1 * m1 + m2 * m2).sqrt() as f64).clamp(0.3, 3.5);
                        if !scale.is_finite() {
                            scale = 1.0;
                        }
                        let yaw = (m6.atan2(m8).to_degrees() as f64).rem_euclid(360.0);
                        obstacles.push(StaticObstacle {
                            id: obj_id,
                            category: tmpl.category,
                            name: tmpl.name.clone(),
                            pos_xy_asl: [x, y, z],
                            radius_m: tmpl.radius_m * scale,
                            phys_radius_m: tmpl.phys_radius_m * scale,
                            height_m: tmpl.height_m * scale,
                            yaw_deg: yaw,
                            enterable_positions: 0,
                        });
                    }

                    if cell_m_hint <= 0.0 && max_coord > 500.0 {
                        let raw_step = max_coord / (resolved_dim as f64);
                        for cand in [1.0, 2.0, 2.5, 3.75, 4.0, 5.0, 7.5, 8.0, 10.0, 12.5] {
                            if (raw_step - cand).abs() / cand < 0.12 {
                                cell_m = cand;
                                world_size_m = (resolved_dim as f64) * cell_m;
                                break;
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(ImportedWrpData {
        world_size_m,
        grid_dim: resolved_dim,
        cell_m,
        elevations,
        obstacles,
        roads: Vec::new(),
    })
}

fn detect_oprw_header_dims(buf: &[u8]) -> (usize, f64) {
    for off in [12_usize, 16, 20, 24] {
        if off + 20 > buf.len() {
            break;
        }
        let tx = read_u32_le(buf, off + 8) as usize;
        let ty = read_u32_le(buf, off + 12) as usize;
        let cell = read_f32_le(buf, off + 16) as f64;
        if tx == ty
            && [512, 1024, 2048, 4096, 8192].contains(&tx)
            && cell.is_finite()
            && (0.5..=64.0).contains(&cell)
        {
            let lg_x = read_u32_le(buf, off) as usize;
            let eff_cell = if lg_x > 0 && lg_x <= tx {
                (lg_x as f64 * cell) / (tx as f64)
            } else {
                cell
            };
            return (tx, eff_cell);
        }
    }
    (0, 0.0)
}

#[inline]
fn read_u32_le(buf: &[u8], off: usize) -> u32 {
    buf.get(off..off + 4)
        .and_then(|s| s.try_into().ok())
        .map(u32::from_le_bytes)
        .unwrap_or(0)
}

#[inline]
fn read_f32_le(buf: &[u8], off: usize) -> f32 {
    buf.get(off..off + 4)
        .and_then(|s| s.try_into().ok())
        .map(f32::from_le_bytes)
        .unwrap_or(0.0)
}
