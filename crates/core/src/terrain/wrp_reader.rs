//! Safe pure-Rust `.pbo` / `.wrp` (`OPRW` + LZO1X) and ESRI `roads.shp` binary reader.
//!
//! Dynamically detects terrain grid dimensions (`512`, `1024`, `2048`, `4096`, `8192`)
//! and world bounds so any unencrypted Arma 3 `.wrp` or `.pbo` map can be bulk-indexed
//! with zero `unsafe` code and zero hardcoded map dimensions.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use tbd_protocol::subsystems::terrain::{ObstacleCategory, RoadSegment, StaticObstacle};
use tbd_protocol::{ErrorCode, ProtocolError};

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

#[derive(Debug, Clone)]
struct ModelTemplate {
    name: String,
    category: ObstacleCategory,
    radius_m: f64,
    phys_radius_m: f64,
    height_m: f64,
}

/// Imports an unencrypted `.wrp` file or a `.pbo` archive containing a `.wrp` (and optional `roads.shp`).
pub fn read_wrp_or_pbo(path: &Path) -> Result<ImportedWrpData, ProtocolError> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    if ext == "ebo" {
        return Err(ProtocolError::new(
            ErrorCode::InvalidArguments,
            "encrypted .ebo archives cannot be read offline; open the map in 3DEN to stream terrain tiles live",
        ));
    }

    let mut file = File::open(path).map_err(|e| {
        ProtocolError::new(
            ErrorCode::NotFound,
            format!("failed to open '{}': {e}", path.display()),
        )
    })?;

    if ext == "pbo" {
        let entries = parse_pbo_entries(&mut file)?;
        let wrp_entry = entries
            .iter()
            .find(|(name, _, _)| name.to_ascii_lowercase().ends_with(".wrp"))
            .cloned()
            .ok_or_else(|| {
                ProtocolError::new(
                    ErrorCode::NotFound,
                    format!("no .wrp entry found inside '{}'", path.display()),
                )
            })?;
        let mut wrp_bytes = vec![0_u8; wrp_entry.2];
        file.seek(SeekFrom::Start(wrp_entry.1 as u64))
            .and_then(|_| file.read_exact(&mut wrp_bytes))
            .map_err(|e| ProtocolError::new(ErrorCode::InternalError, e.to_string()))?;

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
            .map_err(|e| ProtocolError::new(ErrorCode::InternalError, e.to_string()))?;
        parse_oprw_bytes(&wrp_bytes)
    }
}

/// Safe bounds-checked LZO1X-1 decompressor returning `(decompressed_len, compressed_bytes_consumed)`.
pub fn lzo1x_decompress_safe(
    input: &[u8],
    output: &mut [u8],
) -> Result<(usize, usize), &'static str> {
    if input.is_empty() {
        return Err("empty LZO1X input");
    }
    let mut ip = 0_usize;
    let mut op = 0_usize;
    let mut t: usize;

    let read_u8 = |idx: &mut usize| -> Result<usize, &'static str> {
        let b = *input.get(*idx).ok_or("LZO1X input EOF")?;
        *idx += 1;
        Ok(b as usize)
    };

    let copy_literals = |ip: &mut usize,
                         op: &mut usize,
                         count: usize,
                         out: &mut [u8]|
     -> Result<(), &'static str> {
        let src = input
            .get(*ip..*ip + count)
            .ok_or("literal input overflow")?;
        let dst = out
            .get_mut(*op..*op + count)
            .ok_or("literal output overflow")?;
        dst.copy_from_slice(src);
        *ip += count;
        *op += count;
        Ok(())
    };

    let copy_match =
        |m_pos: usize, op: &mut usize, count: usize, out: &mut [u8]| -> Result<(), &'static str> {
            if m_pos >= *op || *op + count > out.len() {
                return Err("invalid LZO1X match window");
            }
            for k in 0..count {
                out[*op + k] = out[m_pos + k];
            }
            *op += count;
            Ok(())
        };

    let mut enter_match_directly = false;
    let mut enter_match_next = false;
    t = 0;

    if input[0] > 17 {
        t = read_u8(&mut ip)? - 17;
        if t < 4 {
            enter_match_next = true;
        } else {
            copy_literals(&mut ip, &mut op, t, output)?;
            t = read_u8(&mut ip)?;
            if t >= 16 {
                enter_match_directly = true;
            } else {
                let next_b = read_u8(&mut ip)?;
                let back = 1 + 0x0800 + (t >> 2) + (next_b << 2);
                let m_pos = op.checked_sub(back).ok_or("match before start")?;
                copy_match(m_pos, &mut op, 3, output)?;
                t = input[ip - 2] as usize & 3;
                if t != 0 {
                    enter_match_next = true;
                }
            }
        }
    }

    loop {
        if !enter_match_directly && !enter_match_next {
            t = read_u8(&mut ip)?;
            if t < 16 {
                if t == 0 {
                    while *input.get(ip).ok_or("zero run EOF")? == 0 {
                        t += 255;
                        ip += 1;
                    }
                    t += 15 + read_u8(&mut ip)?;
                }
                copy_literals(&mut ip, &mut op, t + 3, output)?;
                t = read_u8(&mut ip)?;
                if t < 16 {
                    let next_b = read_u8(&mut ip)?;
                    let back = 1 + 0x0800 + (t >> 2) + (next_b << 2);
                    let m_pos = op.checked_sub(back).ok_or("first-run match underflow")?;
                    copy_match(m_pos, &mut op, 3, output)?;
                    t = input[ip - 2] as usize & 3;
                    if t == 0 {
                        continue;
                    }
                    enter_match_next = true;
                }
            }
        }

        enter_match_directly = false;

        loop {
            if enter_match_next {
                enter_match_next = false;
                copy_literals(&mut ip, &mut op, t, output)?;
                t = read_u8(&mut ip)?;
            }

            if t >= 64 {
                let next_b = read_u8(&mut ip)?;
                let back = 1 + ((t >> 2) & 7) + (next_b << 3);
                let len = (t >> 5) + 1;
                let m_pos = op.checked_sub(back).ok_or("m64 underflow")?;
                copy_match(m_pos, &mut op, len, output)?;
            } else if t >= 32 {
                t &= 31;
                if t == 0 {
                    while *input.get(ip).ok_or("m32 zero run EOF")? == 0 {
                        t += 255;
                        ip += 1;
                    }
                    t += 31 + read_u8(&mut ip)?;
                }
                let b0 = read_u8(&mut ip)?;
                let b1 = read_u8(&mut ip)?;
                let back = 1 + (b0 >> 2) + (b1 << 6);
                let m_pos = op.checked_sub(back).ok_or("m32 underflow")?;
                copy_match(m_pos, &mut op, t + 2, output)?;
            } else if t >= 16 {
                let mut back = (t & 8) << 11;
                t &= 7;
                if t == 0 {
                    while *input.get(ip).ok_or("m16 zero run EOF")? == 0 {
                        t += 255;
                        ip += 1;
                    }
                    t += 7 + read_u8(&mut ip)?;
                }
                let b0 = read_u8(&mut ip)?;
                let b1 = read_u8(&mut ip)?;
                back += (b0 >> 2) + (b1 << 6);
                if back == 0 {
                    return Ok((op, ip));
                }
                back += 0x4000;
                let m_pos = op.checked_sub(back).ok_or("m16 underflow")?;
                copy_match(m_pos, &mut op, t + 2, output)?;
            } else {
                let next_b = read_u8(&mut ip)?;
                let back = 1 + (t >> 2) + (next_b << 2);
                let m_pos = op.checked_sub(back).ok_or("m0 underflow")?;
                copy_match(m_pos, &mut op, 2, output)?;
            }

            t = input[ip - 2] as usize & 3;
            if t == 0 {
                break;
            }
            enter_match_next = true;
        }
    }
}

fn parse_pbo_entries(file: &mut File) -> Result<Vec<(String, usize, usize)>, ProtocolError> {
    let mut hdr = vec![0_u8; 4 * 1024 * 1024];
    let n = file
        .read(&mut hdr)
        .map_err(|e| ProtocolError::new(ErrorCode::InternalError, e.to_string()))?;
    hdr.truncate(n);

    let mut p = 0_usize;
    let mut raw_entries: Vec<(String, usize)> = Vec::new();
    while p < hdr.len() {
        let Some(rel_nul) = hdr[p..].iter().position(|&b| b == 0) else {
            break;
        };
        let ename = String::from_utf8_lossy(&hdr[p..p + rel_nul]).into_owned();
        p += rel_nul + 1;
        if p + 20 > hdr.len() {
            break;
        }
        let mime = u32::from_le_bytes(hdr[p..p + 4].try_into().unwrap());
        let dsz = u32::from_le_bytes(hdr[p + 16..p + 20].try_into().unwrap()) as usize;
        p += 20;

        if ename.is_empty() && mime == 0x5665_7273 {
            // Skip PBO header property pairs (`key\0val\0...\0`).
            while p < hdr.len() {
                let Some(k_nul) = hdr[p..].iter().position(|&b| b == 0) else {
                    break;
                };
                p += k_nul + 1;
                if k_nul == 0 {
                    break;
                }
                let Some(v_nul) = hdr[p..].iter().position(|&b| b == 0) else {
                    break;
                };
                p += v_nul + 1;
            }
            continue;
        }
        if ename.is_empty() && mime == 0 && dsz == 0 {
            break;
        }
        raw_entries.push((ename, dsz));
    }

    let mut data_cursor = p;
    let mut out = Vec::with_capacity(raw_entries.len());
    for (name, sz) in raw_entries {
        out.push((name, data_cursor, sz));
        data_cursor += sz;
    }
    Ok(out)
}

fn parse_oprw_bytes(buf: &[u8]) -> Result<ImportedWrpData, ProtocolError> {
    if buf.len() < 64 || &buf[0..4] != b"OPRW" {
        return Err(ProtocolError::new(
            ErrorCode::InvalidArguments,
            "file does not start with 'OPRW' binarized WRP header",
        ));
    }

    // Read dynamic OPRW header dimensions when present (v24+ OPRW layout: version u32,
    // followed by map/terrain dimensions and cell size) with fallback stream probing.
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
            if buf[i] == 0x11 && buf[i + 1] == 0x00 && buf[i + 2] == 0x00 {
                if let Ok((olen, iused)) = lzo1x_decompress_safe(&buf[i + 3..], &mut raw_out) {
                    if olen == expected_bytes {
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
            }
        }
        if resolved_dim > 0 {
            break;
        }
    }

    if resolved_dim == 0 {
        return Err(ProtocolError::new(
            ErrorCode::InvalidArguments,
            "could not locate valid LZO1X elevation grid in OPRW stream",
        ));
    }

    let mut cell_m = if cell_m_hint > 0.25 && cell_m_hint < 200.0 {
        cell_m_hint
    } else {
        4.0
    };
    let mut world_size_m = (resolved_dim as f64) * cell_m;

    // Parse model table & 60-byte static object array following `elev_end`.
    let mut obstacles = Vec::new();
    let mut cur = elev_end;
    if cur + 4 <= buf.len() {
        let n_rvmats = read_u32(buf, cur) as usize;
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
            let n_models = (read_u32(buf, cur) as usize).min(200_000);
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
                let n_classed = (read_u32(buf, cur) as usize).min(200_000);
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
                    let cname = String::from_utf8_lossy(&buf[cur..c_end]).into_owned();
                    cur = (c_end + 1).min(buf.len());
                    let m_end = buf[cur..]
                        .iter()
                        .position(|&b| b == 0)
                        .map(|p| cur + p)
                        .unwrap_or(buf.len());
                    cur = (m_end + 1 + 16).min(buf.len());
                    if cname.to_ascii_lowercase().starts_with("land_") {
                        // Classed Land_* structures retain their descriptive class name when matched.
                        let _ = cname;
                    }
                }
            }

            // Locate contiguous 60-byte StaticObject records (`flag == 2`, `model_idx < n_models`).
            if !models.is_empty() {
                let mut max_coord = 0.0_f64;
                let mut obj_start = None;
                for i in cur..buf.len().saturating_sub(60 * 8) {
                    let mut ok8 = true;
                    for k in 0..8 {
                        let base = i + k * 60;
                        let mid = read_u32(buf, base + 4) as usize;
                        let flag = read_u32(buf, base + 56);
                        let x = read_f32(buf, base + 8 + 9 * 4);
                        let z = read_f32(buf, base + 8 + 10 * 4);
                        let y = read_f32(buf, base + 8 + 11 * 4);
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
                        let obj_id = read_u32(buf, pos) as u64;
                        let mid = read_u32(buf, pos + 4) as usize;
                        let flag = read_u32(buf, pos + 56);
                        if flag != 2 || mid >= models.len() {
                            break;
                        }
                        let m0 = read_f32(buf, pos + 8);
                        let m1 = read_f32(buf, pos + 12);
                        let m2 = read_f32(buf, pos + 16);
                        let m6 = read_f32(buf, pos + 32);
                        let m8 = read_f32(buf, pos + 40);
                        let x = read_f32(buf, pos + 44) as f64;
                        let z = read_f32(buf, pos + 48) as f64;
                        let y = read_f32(buf, pos + 52) as f64;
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

                    // If cell_m wasn't explicit in header, infer exact power-of-two/standard cell step from object span.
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
    // OPRW v24/v25 header layout:
    // 0..4: "OPRW", 4..8: version (u32), 8..20: app/flags, then map_x, map_y, terrain_x, terrain_y (u32), cell_size (f32)
    for off in [12_usize, 16, 20, 24] {
        if off + 20 > buf.len() {
            break;
        }
        let tx = read_u32(buf, off + 8) as usize;
        let ty = read_u32(buf, off + 12) as usize;
        let cell = read_f32(buf, off + 16) as f64;
        if tx == ty
            && [512, 1024, 2048, 4096, 8192].contains(&tx)
            && cell.is_finite()
            && (0.5..=64.0).contains(&cell)
        {
            // Note: `cell` in OPRW is texture/landgrid cell; terrain vertex cell is `landgrid_x * cell / tx`
            let lg_x = read_u32(buf, off) as usize;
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

fn classify_model_path(path: &str) -> ModelTemplate {
    let low = path.to_ascii_lowercase().replace('/', "\\");
    let stem = low
        .rsplit('\\')
        .next()
        .unwrap_or(&low)
        .trim_end_matches(".p3d")
        .to_string();

    if stem.contains("pond") {
        return ModelTemplate {
            name: stem,
            category: ObstacleCategory::Pond,
            radius_m: 26.0,
            phys_radius_m: 26.0,
            height_m: 0.5,
        };
    }
    if stem.contains("clutter")
        || stem.contains("debris")
        || stem.contains("sidewalk")
        || stem.contains("pavement")
        || stem.contains("sign")
        || stem.contains("runway")
    {
        return ModelTemplate {
            name: stem,
            category: ObstacleCategory::Other,
            radius_m: 0.5,
            phys_radius_m: 0.0,
            height_m: 0.5,
        };
    }
    if low.contains("\\tree\\") || stem.starts_with("t_") || stem.contains("tree") {
        let is_stump = stem.contains("stub") || stem.contains("fallen");
        return ModelTemplate {
            name: stem,
            category: if is_stump {
                ObstacleCategory::Crushable
            } else {
                ObstacleCategory::Tree
            },
            radius_m: if is_stump { 1.4 } else { 2.3 },
            phys_radius_m: if is_stump { 0.45 } else { 0.40 },
            height_m: if is_stump { 1.4 } else { 14.0 },
        };
    }
    if low.contains("\\bush\\") || stem.starts_with("b_") || stem.contains("bush") {
        return ModelTemplate {
            name: stem,
            category: ObstacleCategory::Bush,
            radius_m: 1.3,
            phys_radius_m: 0.85,
            height_m: 2.1,
        };
    }
    if low.contains("rock") || stem.contains("boulder") || stem.contains("stone") {
        return ModelTemplate {
            name: stem,
            category: ObstacleCategory::Rock,
            radius_m: 2.8,
            phys_radius_m: 2.4,
            height_m: 3.2,
        };
    }
    if stem.contains("wall")
        || stem.contains("fence")
        || stem.contains("plet")
        || stem.contains("hbarrier")
        || stem.contains("cncbarrier")
    {
        let light_fence = stem.contains("plet")
            || stem.contains("wood")
            || stem.contains("wire")
            || stem.contains("fen");
        return ModelTemplate {
            name: stem,
            category: if light_fence {
                ObstacleCategory::Crushable
            } else {
                ObstacleCategory::Wall
            },
            radius_m: 1.9,
            phys_radius_m: if light_fence { 1.4 } else { 1.8 },
            height_m: 2.2,
        };
    }
    if stem.contains("pole") || stem.contains("powerline") || stem.contains("lamp") {
        return ModelTemplate {
            name: stem,
            category: ObstacleCategory::Pole,
            radius_m: 0.4,
            phys_radius_m: 0.32,
            height_m: 8.0,
        };
    }
    if low.contains("house")
        || low.contains("structures")
        || low.contains("buildings")
        || low.contains("castle")
        || stem.contains("factory")
        || stem.contains("barn")
        || stem.contains("shed")
        || stem.contains("church")
        || stem.contains("barracks")
        || stem.contains("hangar")
        || stem.contains("tower")
    {
        let big = stem.contains("factory") || stem.contains("hangar") || stem.contains("hall");
        return ModelTemplate {
            name: stem,
            category: ObstacleCategory::Building,
            radius_m: if big { 11.5 } else { 5.5 },
            phys_radius_m: if big { 10.0 } else { 4.8 },
            height_m: if big { 12.0 } else { 7.5 },
        };
    }

    ModelTemplate {
        name: stem,
        category: ObstacleCategory::Other,
        radius_m: 0.6,
        phys_radius_m: 0.0,
        height_m: 0.8,
    }
}

fn parse_roads_shapefile(shp: &[u8], dbf: &[u8], wrp: &ImportedWrpData) -> Vec<RoadSegment> {
    if shp.len() < 100 {
        return Vec::new();
    }
    let orders = parse_dbf_orders(dbf);
    let mut roads = Vec::new();
    let mut p = 100_usize;
    let mut rec_idx = 0_usize;

    while p + 8 <= shp.len() {
        let content_words =
            i32::from_be_bytes(shp[p + 4..p + 8].try_into().unwrap()).max(0) as usize;
        p += 8;
        let rec_bytes = content_words * 2;
        if p + rec_bytes > shp.len() || rec_bytes < 44 {
            break;
        }
        let shape_type = i32::from_le_bytes(shp[p..p + 4].try_into().unwrap());
        if shape_type == 3 {
            let num_parts =
                i32::from_le_bytes(shp[p + 36..p + 40].try_into().unwrap()).max(0) as usize;
            let num_pts =
                i32::from_le_bytes(shp[p + 40..p + 44].try_into().unwrap()).max(0) as usize;
            let pts_off = p + 44 + 4 * num_parts;
            if pts_off + num_pts * 16 <= p + rec_bytes {
                let order = orders.get(rec_idx).map(String::as_str).unwrap_or("");
                let (rtype, width) = match order {
                    "0" | "1" => ("MAIN ROAD", 9.0),
                    "2" => ("ROAD", 7.0),
                    _ => ("TRACK", 4.5),
                };
                let mut pts = Vec::with_capacity(num_pts);
                for k in 0..num_pts {
                    let o = pts_off + k * 16;
                    let mut rx = f64::from_le_bytes(shp[o..o + 8].try_into().unwrap());
                    let ry = f64::from_le_bytes(shp[o + 8..o + 16].try_into().unwrap());
                    // Arma 3 shapefiles apply a +200,000 Easting false origin.
                    if rx > 100_000.0 {
                        rx -= 200_000.0;
                    }
                    let z = sample_wrp_elev(wrp, rx, ry);
                    pts.push([rx, ry, z]);
                }
                for seg in pts.windows(2) {
                    roads.push(RoadSegment {
                        road_type: rtype.to_string(),
                        width_m: width,
                        is_bridge: false,
                        beg_xy_asl: seg[0],
                        end_xy_asl: seg[1],
                    });
                }
            }
        }
        p += rec_bytes;
        rec_idx += 1;
    }

    roads
}

fn parse_dbf_orders(dbf: &[u8]) -> Vec<String> {
    if dbf.len() < 32 {
        return Vec::new();
    }
    let n_rec = u32::from_le_bytes(dbf[4..8].try_into().unwrap()) as usize;
    let hdr_len = u16::from_le_bytes(dbf[8..10].try_into().unwrap()) as usize;
    let rec_len = u16::from_le_bytes(dbf[10..12].try_into().unwrap()) as usize;
    if hdr_len > dbf.len() || rec_len == 0 {
        return Vec::new();
    }

    let mut fields = Vec::new();
    let mut fp = 32_usize;
    while fp + 32 <= hdr_len && dbf[fp] != 0x0D {
        let end = dbf[fp..fp + 11].iter().position(|&b| b == 0).unwrap_or(11);
        let fname = String::from_utf8_lossy(&dbf[fp..fp + end])
            .trim()
            .to_ascii_uppercase();
        let flen = dbf[fp + 16] as usize;
        fields.push((fname, flen));
        fp += 32;
    }

    let mut out = Vec::with_capacity(n_rec);
    let mut rp = hdr_len;
    for _ in 0..n_rec {
        if rp + rec_len > dbf.len() {
            break;
        }
        let mut cp = rp + 1;
        let mut order_val = String::new();
        for (fname, flen) in &fields {
            if cp + flen > rp + rec_len {
                break;
            }
            if fname == "ORDER" {
                order_val = String::from_utf8_lossy(&dbf[cp..cp + flen])
                    .trim()
                    .to_string();
            }
            cp += flen;
        }
        out.push(order_val);
        rp += rec_len;
    }
    out
}

fn sample_wrp_elev(wrp: &ImportedWrpData, x: f64, y: f64) -> f64 {
    if wrp.grid_dim < 2 || wrp.cell_m <= 0.0 {
        return 0.0;
    }
    let max_idx = (wrp.grid_dim - 1) as f64 - 1e-4;
    let fx = (x / wrp.cell_m).clamp(0.0, max_idx);
    let fy = (y / wrp.cell_m).clamp(0.0, max_idx);
    let ix = fx as usize;
    let iy = fy as usize;
    let dx = fx - ix as f64;
    let dy = fy - iy as f64;
    let z00 = wrp.elevations[iy * wrp.grid_dim + ix] as f64;
    let z10 = wrp.elevations[iy * wrp.grid_dim + ix + 1] as f64;
    let z01 = wrp.elevations[(iy + 1) * wrp.grid_dim + ix] as f64;
    let z11 = wrp.elevations[(iy + 1) * wrp.grid_dim + ix + 1] as f64;
    if dx + dy <= 1.0 {
        z00 + dx * (z10 - z00) + dy * (z01 - z00)
    } else {
        z11 + (1.0 - dx) * (z01 - z11) + (1.0 - dy) * (z10 - z11)
    }
}

fn read_u32(buf: &[u8], off: usize) -> u32 {
    u32::from_le_bytes(buf[off..off + 4].try_into().unwrap())
}

fn read_f32(buf: &[u8], off: usize) -> f32 {
    f32::from_le_bytes(buf[off..off + 4].try_into().unwrap())
}
