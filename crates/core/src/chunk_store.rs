//! Bounded in-memory cache of multi-chunk UTF-8 payloads awaiting retrieval via `chunk.fetch`.

use parking_lot::Mutex;
use std::collections::{HashMap, VecDeque};
use tbd_protocol::{
    compute_utf8_chunks, ErrorCode, ProtocolError, TransferDescriptor, DEFAULT_CHUNK_BYTE_LIMIT,
};

/// Maximum concurrent multi-chunk transfers retained before FIFO eviction.
pub const MAX_CACHED_TRANSFERS: usize = 64;

struct StagedTransfer {
    payload: String,
    chunks: Vec<(usize, usize)>,
}

struct ChunkStoreInner {
    next_id: u64,
    order: VecDeque<String>,
    entries: HashMap<String, StagedTransfer>,
}

/// Thread-safe cache of UTF-8-chunked JSON payloads keyed by `transfer_id`.
pub struct ChunkStore {
    inner: Mutex<ChunkStoreInner>,
}

impl Default for ChunkStore {
    fn default() -> Self {
        Self::new()
    }
}

impl ChunkStore {
    /// Creates an empty [`ChunkStore`].
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(ChunkStoreInner {
                next_id: 1,
                order: VecDeque::new(),
                entries: HashMap::new(),
            }),
        }
    }

    /// Stages `payload` into UTF-8 chunks of at most `max_chunk_bytes` and returns its descriptor.
    pub fn stage(&self, payload: String, max_chunk_bytes: usize) -> TransferDescriptor {
        let limit = if max_chunk_bytes == 0 {
            DEFAULT_CHUNK_BYTE_LIMIT
        } else {
            max_chunk_bytes
        };
        let chunks = compute_utf8_chunks(payload.as_bytes(), limit);
        let total_bytes = payload.len();
        let chunk_count = chunks.len();

        let mut guard = self.inner.lock();
        let transfer_id = format!("tx_{}", guard.next_id);
        guard.next_id += 1;

        while guard.entries.len() >= MAX_CACHED_TRANSFERS {
            if let Some(oldest) = guard.order.pop_front() {
                guard.entries.remove(&oldest);
            } else {
                break;
            }
        }

        guard.order.push_back(transfer_id.clone());
        guard
            .entries
            .insert(transfer_id.clone(), StagedTransfer { payload, chunks });

        TransferDescriptor {
            transfer_id,
            total_bytes,
            chunk_count,
        }
    }

    /// Retrieves chunk `index` for `transfer_id`, automatically evicting the transfer
    /// once its final chunk has been read.
    pub fn fetch(&self, transfer_id: &str, index: usize) -> Result<String, ProtocolError> {
        let mut guard = self.inner.lock();
        let (slice, is_last) = {
            let entry = guard.entries.get(transfer_id).ok_or_else(|| {
                ProtocolError::new(
                    ErrorCode::TransferNotFound,
                    format!("transfer '{transfer_id}' not found or expired"),
                )
            })?;
            let &(start, end) = entry.chunks.get(index).ok_or_else(|| {
                ProtocolError::new(
                    ErrorCode::ChunkOutOfRange,
                    format!(
                        "chunk index {index} out of bounds (chunk_count = {})",
                        entry.chunks.len()
                    ),
                )
            })?;
            (
                entry.payload[start..end].to_string(),
                index + 1 == entry.chunks.len(),
            )
        };

        if is_last {
            guard.entries.remove(transfer_id);
            guard.order.retain(|id| id != transfer_id);
        }

        Ok(slice)
    }

    /// Returns the number of currently staged transfers.
    pub fn active_count(&self) -> usize {
        self.inner.lock().entries.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stages_fetches_and_evicts_on_final_chunk() {
        let store = ChunkStore::new();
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
        let store = ChunkStore::new();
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
}
