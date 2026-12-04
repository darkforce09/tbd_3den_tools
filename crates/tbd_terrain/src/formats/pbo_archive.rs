//! Unencrypted Arma 3 `.pbo` archive header entry reader.

use crate::error::{Result, TerrainError};
use std::io::Read;

/// Entry tuple `(relative_path, byte_offset, byte_length)` parsed from a `.pbo` header.
pub(crate) type PboEntry = (String, usize, usize);

/// Parses the PBO header entry table from `reader` and returns `(name, offset, size)` records.
pub(crate) fn parse_pbo_entries(reader: &mut impl Read) -> Result<Vec<PboEntry>> {
    let mut hdr = vec![0_u8; 4 * 1024 * 1024];
    let n = reader
        .read(&mut hdr)
        .map_err(|e| TerrainError::Io(e.to_string()))?;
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
        let Some(mime) = read_u32_le(&hdr, p) else {
            break;
        };
        let Some(dsz) = read_u32_le(&hdr, p + 16).map(|v| v as usize) else {
            break;
        };
        p += 20;

        if ename.is_empty() && mime == 0x5665_7273 {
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

fn read_u32_le(buf: &[u8], off: usize) -> Option<u32> {
    let slice: [u8; 4] = buf.get(off..off + 4)?.try_into().ok()?;
    Some(u32::from_le_bytes(slice))
}
