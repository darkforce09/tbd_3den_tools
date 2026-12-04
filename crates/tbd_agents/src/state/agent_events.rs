//! Bounded, monotonically sequenced live agent event ring for pull/long-poll consumers.

use serde_json::Value;
use std::collections::VecDeque;
use tbd_protocol::messages::agent_sessions::AgentEventDto;

/// Maximum events retained in memory before oldest entries are evicted.
pub const MAX_EVENT_RING_LEN: usize = 512;

/// Monotonic ring buffer storing streaming ACP deltas, tool calls, permission requests, and turn events.
#[derive(Debug, Default)]
pub struct AgentEventRing {
    next_seq: u64,
    events: VecDeque<AgentEventDto>,
}

impl AgentEventRing {
    /// Appends a new event and returns its assigned monotonic sequence number.
    pub fn push(&mut self, live_session_id: Option<u32>, kind: &str, payload: Value) -> u64 {
        self.next_seq = self.next_seq.saturating_add(1);
        let seq = self.next_seq;
        self.events.push_back(AgentEventDto {
            seq,
            live_session_id,
            kind: kind.to_string(),
            payload,
        });
        while self.events.len() > MAX_EVENT_RING_LEN {
            self.events.pop_front();
        }
        seq
    }

    /// Returns the latest sequence number ever emitted (`0` if none yet).
    pub fn latest_seq(&self) -> u64 {
        self.next_seq
    }

    /// Returns all retained events with `seq > after_seq`, optionally filtered to `live_session_id`.
    pub fn events_after(&self, after_seq: u64, live_session_id: Option<u32>) -> Vec<AgentEventDto> {
        self.events
            .iter()
            .filter(|ev| {
                ev.seq > after_seq
                    && live_session_id.is_none_or(|id| ev.live_session_id == Some(id))
            })
            .cloned()
            .collect()
    }
}
