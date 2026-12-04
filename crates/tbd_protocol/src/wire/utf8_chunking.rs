//! UTF-8-aware byte chunking for Arma 3 `callExtension` output buffers.

use std::cmp;

/// Default maximum payload bytes per `callExtension` chunk transfer.
///
/// Arma 3 provides a ~10 KB output buffer; 8192 bytes leaves ample headroom
/// for NUL termination and any envelope framing.
pub const DEFAULT_CHUNK_BYTE_LIMIT: usize = 8192;

/// Splits `data` into contiguous `(start, end)` byte ranges of at most
/// `max_chunk_bytes`, snapping each cut backward to a UTF-8 codepoint boundary
/// so multi-byte characters are never split across chunks.
///
/// `max_chunk_bytes` values smaller than 4 are clamped to 4 so any valid UTF-8
/// scalar value fits within a single chunk.
pub fn compute_utf8_chunks(data: &[u8], max_chunk_bytes: usize) -> Vec<(usize, usize)> {
    let limit = cmp::max(max_chunk_bytes, 4);
    let len = data.len();
    if len == 0 {
        return Vec::new();
    }

    let mut chunks = Vec::with_capacity(len / limit + 1);
    let mut start = 0;
    while start < len {
        let mut end = cmp::min(start + limit, len);
        while end > start && end < len && (data[end] & 0xC0) == 0x80 {
            end -= 1;
        }
        if end == start {
            // Malformed UTF-8 continuation run exceeding `limit`; make forward progress.
            end = cmp::min(start + limit, len);
        }
        chunks.push((start, end));
        start = end;
    }
    chunks
}

/// Returns the longest valid UTF-8 prefix of `text` occupying at most `max_bytes`.
pub fn truncate_utf8_prefix(text: &str, max_bytes: usize) -> &str {
    if text.len() <= max_bytes {
        return text;
    }
    let mut end = max_bytes;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}
