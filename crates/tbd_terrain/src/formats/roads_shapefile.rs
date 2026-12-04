//! ESRI `roads.shp` and `roads.dbf` road-network polyline decoder for Arma 3 `.pbo` maps.

use crate::formats::wrp_pbo_loader::ImportedWrpData;
use crate::world::surface_sampling::split_quad;
use tbd_protocol::messages::terrain::RoadSegment;

/// Extracts road polylines from `roads.shp` / `roads.dbf` bytes and drapes them onto `wrp`.
pub(crate) fn parse_roads_shapefile(
    shp: &[u8],
    dbf: &[u8],
    wrp: &ImportedWrpData,
) -> Vec<RoadSegment> {
    if shp.len() < 100 {
        return Vec::new();
    }
    let orders = parse_dbf_orders(dbf);
    let mut roads = Vec::new();
    let mut p = 100_usize;
    let mut rec_idx = 0_usize;

    while p + 8 <= shp.len() {
        let content_words = read_i32_be(shp, p + 4).max(0) as usize;
        p += 8;
        let rec_bytes = content_words * 2;
        if p + rec_bytes > shp.len() || rec_bytes < 44 {
            break;
        }
        let shape_type = read_i32_le(shp, p);
        if shape_type == 3 {
            let num_parts = read_i32_le(shp, p + 36).max(0) as usize;
            let num_pts = read_i32_le(shp, p + 40).max(0) as usize;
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
                    let mut rx = read_f64_le(shp, o);
                    let ry = read_f64_le(shp, o + 8);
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
    let n_rec = read_u32_le(dbf, 4) as usize;
    let hdr_len = read_u16_le(dbf, 8) as usize;
    let rec_len = read_u16_le(dbf, 10) as usize;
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
    split_quad(z00, z10, z01, z11, dx, dy)
}

#[inline]
fn read_u16_le(buf: &[u8], off: usize) -> u16 {
    buf.get(off..off + 2)
        .and_then(|s| s.try_into().ok())
        .map(u16::from_le_bytes)
        .unwrap_or(0)
}

#[inline]
fn read_u32_le(buf: &[u8], off: usize) -> u32 {
    buf.get(off..off + 4)
        .and_then(|s| s.try_into().ok())
        .map(u32::from_le_bytes)
        .unwrap_or(0)
}

#[inline]
fn read_i32_le(buf: &[u8], off: usize) -> i32 {
    buf.get(off..off + 4)
        .and_then(|s| s.try_into().ok())
        .map(i32::from_le_bytes)
        .unwrap_or(0)
}

#[inline]
fn read_i32_be(buf: &[u8], off: usize) -> i32 {
    buf.get(off..off + 4)
        .and_then(|s| s.try_into().ok())
        .map(i32::from_be_bytes)
        .unwrap_or(0)
}

#[inline]
fn read_f64_le(buf: &[u8], off: usize) -> f64 {
    buf.get(off..off + 8)
        .and_then(|s| s.try_into().ok())
        .map(f64::from_le_bytes)
        .unwrap_or(0.0)
}
