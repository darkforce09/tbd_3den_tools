//! `"Ask AI"` long-poll event ring and asynchronous local loopback webhook delivery.

use crate::transport::http_wire_codec::post_loopback_webhook;
use parking_lot::{Condvar, Mutex};
use std::collections::VecDeque;
use std::time::{Duration, Instant};
use tbd_protocol::messages::ai_bridge::{AskAiEvent, EventsWaitResponse};

/// Maximum buffered `"Ask AI"` events retained for `/events/wait` consumers.
const MAX_BUFFERED_ASK_EVENTS: usize = 64;

struct AskRingInner {
    seq: u64,
    events: VecDeque<AskAiEvent>,
}

/// Thread-safe monotonic event ring for 3DEN `"Ask AI"` prompt submissions.
pub struct AskAiEventRing {
    inner: Mutex<AskRingInner>,
    cv: Condvar,
}

impl Default for AskAiEventRing {
    fn default() -> Self {
        Self::new()
    }
}

impl AskAiEventRing {
    /// Creates an empty [`AskAiEventRing`].
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(AskRingInner {
                seq: 0,
                events: VecDeque::new(),
            }),
            cv: Condvar::new(),
        }
    }

    /// Appends an [`AskAiEvent`], assigns its monotonic sequence number, wakes `/events/wait`
    /// long-pollers, and triggers `webhook_url` asynchronously when configured.
    pub fn push(&self, mut event: AskAiEvent, webhook_url: Option<String>) -> u64 {
        let assigned_seq = {
            let mut ring = self.inner.lock();
            ring.seq += 1;
            event.seq = ring.seq;
            while ring.events.len() >= MAX_BUFFERED_ASK_EVENTS {
                ring.events.pop_front();
            }
            ring.events.push_back(event.clone());
            ring.seq
        };
        self.cv.notify_all();

        if let Some(url) = webhook_url
            && let Ok(payload) = serde_json::to_string(&event)
        {
            std::thread::spawn(move || {
                let _ = post_loopback_webhook(&url, &payload);
            });
        }

        assigned_seq
    }

    /// Blocks up to `timeout_ms` (clamped to `30_000` ms) until an event with `seq > after_seq` arrives.
    pub fn wait(&self, after_seq: u64, timeout_ms: u64) -> EventsWaitResponse {
        let capped_ms = timeout_ms.min(30_000);
        let deadline = Instant::now() + Duration::from_millis(capped_ms);
        let mut ring = self.inner.lock();
        while ring.seq <= after_seq && capped_ms > 0 {
            let now = Instant::now();
            if now >= deadline {
                break;
            }
            let _ = self.cv.wait_for(&mut ring, deadline - now);
        }

        let events: Vec<AskAiEvent> = ring
            .events
            .iter()
            .filter(|ev| ev.seq > after_seq)
            .cloned()
            .collect();
        EventsWaitResponse {
            seq: ring.seq,
            has_new: !events.is_empty(),
            events,
        }
    }
}
