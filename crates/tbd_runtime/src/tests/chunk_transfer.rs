//! Unit tests for UTF-8 chunk staging, retrieval, and FIFO eviction.

use crate::resources::{ChunkTransferStore, MAX_CACHED_TRANSFERS};
use tbd_protocol::{DEFAULT_CHUNK_BYTE_LIMIT, ErrorCode};

#[test]
fn stages_fetches_and_evicts_on_final_chunk() {
    let store = ChunkTransferStore::new();
    let text = "🎯".repeat(3000); // 12,000 bytes -> 2 chunks at 8192 limit
    let desc = store.stage(text.clone(), DEFAULT_CHUNK_BYTE_LIMIT);
    assert_eq!(desc.total_bytes, text.len());
    assert_eq!(desc.chunk_count, 2);
    assert_eq!(store.active_count(), 1);

    let part0 = store.fetch(&desc.transfer_id, 0).unwrap();
    assert_eq!(store.active_count(), 1);
    let part1 = store.fetch(&desc.transfer_id, 1).unwrap();
    assert_eq!(store.active_count(), 0);
    assert_eq!(format!("{part0}{part1}"), text);

    let err = store.fetch(&desc.transfer_id, 0).unwrap_err();
    assert_eq!(err.code, ErrorCode::TransferNotFound);
}

#[test]
fn evicts_oldest_transfer_when_capacity_exceeded() {
    let store = ChunkTransferStore::new();
    let mut first_id = String::new();
    for i in 0..=MAX_CACHED_TRANSFERS {
        let desc = store.stage(format!("payload-{i}"), 64);
        if i == 0 {
            first_id = desc.transfer_id;
        }
    }
    assert_eq!(store.active_count(), MAX_CACHED_TRANSFERS);
    assert_eq!(
        store.fetch(&first_id, 0).unwrap_err().code,
        ErrorCode::TransferNotFound
    );
}
