use crate::wire::{DEFAULT_CHUNK_BYTE_LIMIT, compute_utf8_chunks, truncate_utf8_prefix};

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
    assert!(
        chunks
            .iter()
            .all(|&(start, end)| end > start && end - start <= DEFAULT_CHUNK_BYTE_LIMIT)
    );
}

#[test]
fn multibyte_sequences_across_boundaries_never_split() {
    let mut text = "a".repeat(DEFAULT_CHUNK_BYTE_LIMIT - 1);
    text.push_str(&"é".repeat(16));
    text.push_str(&"b".repeat(DEFAULT_CHUNK_BYTE_LIMIT - 31));
    text.push_str(&"€".repeat(16));
    text.push_str(&"c".repeat(DEFAULT_CHUNK_BYTE_LIMIT - 47));
    text.push_str(&"🎯".repeat(16));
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
