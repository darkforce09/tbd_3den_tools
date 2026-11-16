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

#[cfg(test)]
mod tests {
    use super::*;

    fn ascii_chunk_count(len: usize) -> usize {
        compute_utf8_chunks(&vec![b'a'; len], DEFAULT_CHUNK_BYTE_LIMIT).len()
    }

    #[test]
    fn chunk_counts_at_exact_boundaries() {
        assert_eq!(ascii_chunk_count(0), 0);
        assert_eq!(ascii_chunk_count(1), 1);
        assert_eq!(ascii_chunk_count(DEFAULT_CHUNK_BYTE_LIMIT - 1), 1);
        assert_eq!(ascii_chunk_count(DEFAULT_CHUNK_BYTE_LIMIT), 1);
        assert_eq!(ascii_chunk_count(DEFAULT_CHUNK_BYTE_LIMIT + 1), 2);
        assert_eq!(ascii_chunk_count(DEFAULT_CHUNK_BYTE_LIMIT * 2), 2);
        assert_eq!(ascii_chunk_count(DEFAULT_CHUNK_BYTE_LIMIT * 2 + 1), 3);
    }

    #[test]
    fn chunks_are_contiguous_and_bounded() {
        let data = vec![b'x'; 27_500];
        let chunks = compute_utf8_chunks(&data, DEFAULT_CHUNK_BYTE_LIMIT);
        assert_eq!(chunks.first().map(|c| c.0), Some(0));
        assert_eq!(chunks.last().map(|c| c.1), Some(data.len()));
        for pair in chunks.windows(2) {
            assert_eq!(pair[0].1, pair[1].0);
        }
        assert!(chunks
            .iter()
            .all(|&(start, end)| end > start && end - start <= DEFAULT_CHUNK_BYTE_LIMIT));
    }

    #[test]
    fn multibyte_sequences_across_boundaries_never_split() {
        let mut text = "a".repeat(DEFAULT_CHUNK_BYTE_LIMIT - 1);
        text.push_str(&"é".repeat(16)); // 2-byte UTF-8
        text.push_str(&"b".repeat(DEFAULT_CHUNK_BYTE_LIMIT - 31));
        text.push_str(&"€".repeat(16)); // 3-byte UTF-8
        text.push_str(&"c".repeat(DEFAULT_CHUNK_BYTE_LIMIT - 47));
        text.push_str(&"🎯".repeat(16)); // 4-byte UTF-8
        text.push_str(&"z".repeat(4096));

        let bytes = text.as_bytes();
        let chunks = compute_utf8_chunks(bytes, DEFAULT_CHUNK_BYTE_LIMIT);
        let mut rebuilt = String::with_capacity(text.len());
        for &(start, end) in &chunks {
            assert!(end - start <= DEFAULT_CHUNK_BYTE_LIMIT);
            let piece = std::str::from_utf8(&bytes[start..end])
                .expect("chunk boundary must never split a UTF-8 scalar");
            rebuilt.push_str(piece);
        }
        assert_eq!(rebuilt, text);
    }

    #[test]
    fn truncate_utf8_prefix_snaps_to_char_boundary() {
        let s = "ab🎯cd";
        assert_eq!(truncate_utf8_prefix(s, 0), "");
        assert_eq!(truncate_utf8_prefix(s, 2), "ab");
        assert_eq!(truncate_utf8_prefix(s, 3), "ab");
        assert_eq!(truncate_utf8_prefix(s, 5), "ab");
        assert_eq!(truncate_utf8_prefix(s, 6), "ab🎯");
        assert_eq!(truncate_utf8_prefix(s, 100), s);
    }
}
