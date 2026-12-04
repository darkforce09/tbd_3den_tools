//! Bounded in-memory cache of multi-chunk UTF-8 payloads awaiting retrieval via `chunk.fetch`.

use parking_lot::Mutex;
use std::collections::{HashMap, VecDeque};
use tbd_protocol::{
    DEFAULT_CHUNK_BYTE_LIMIT, ErrorCode, ProtocolError, TransferDescriptor, compute_utf8_chunks,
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
pub struct ChunkTransferStore {
    inner: Mutex<ChunkStoreInner>,
}

impl Default for ChunkTransferStore {
    fn default() -> Self {
        Self::new()
    }
}

impl ChunkTransferStore {
    /// Creates an empty [`ChunkTransferStore`].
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

    /// Retrieves chunk `index` for `transfer_id`, evicting the transfer once the final chunk is read.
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
