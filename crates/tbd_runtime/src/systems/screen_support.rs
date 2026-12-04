//! Shared helpers for the screen subsystems: typed SQF calls and waiting for the set of
//! open displays to change after a UI action.

use crate::resources::WorldResources;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::time::{Duration, Instant};
use tbd_protocol::{ErrorCode, ProtocolError};

const DISPLAY_POLL_INTERVAL: Duration = Duration::from_millis(100);

/// Removes top-level `null` fields from RPC parameters: SQF HashMaps store JSON `null` as
/// nil, which `getOrDefault` would return instead of its default.
pub(crate) fn args(mut params: Value) -> Value {
    if let Value::Object(map) = &mut params {
        map.retain(|_, v| !v.is_null());
    }
    params
}

/// Decodes the result of the SQF RPC `method` into `T`.
pub(crate) fn decode<T: DeserializeOwned>(method: &str, raw: Value) -> Result<T, ProtocolError> {
    serde_json::from_value(raw).map_err(|e| {
        ProtocolError::new(
            ErrorCode::InternalError,
            format!("invalid {method} response from SQF: {e}"),
        )
    })
}

/// Reads the IDDs of every open display, bottom to top.
pub(crate) fn open_display_idds(resources: &WorldResources) -> Result<Vec<i32>, ProtocolError> {
    let raw = resources
        .bridge_rpc
        .call_sqf("list_displays", json!({}), Duration::from_secs(10))?;
    Ok(raw
        .get("displays")
        .and_then(Value::as_array)
        .map(|displays| {
            displays
                .iter()
                .filter_map(|d| d.get("idd").and_then(Value::as_i64))
                .map(|idd| idd as i32)
                .collect()
        })
        .unwrap_or_default())
}

/// Polls the open displays until they differ from `before` or `wait_ms` (capped at 15 s)
/// elapses; returns the last observed list.
pub(crate) fn wait_for_display_change(
    resources: &WorldResources,
    before: &[i32],
    wait_ms: u64,
) -> Vec<i32> {
    wait_for_displays(resources, wait_ms, |idds| idds != before).unwrap_or_else(|| before.to_vec())
}

/// Polls the open displays until `done` accepts them or `wait_ms` (capped at 15 s) elapses;
/// returns the accepted list, or `None` on timeout.
pub(crate) fn wait_for_displays(
    resources: &WorldResources,
    wait_ms: u64,
    done: impl Fn(&[i32]) -> bool,
) -> Option<Vec<i32>> {
    let deadline = Instant::now() + Duration::from_millis(wait_ms.min(15_000));
    loop {
        if let Ok(idds) = open_display_idds(resources)
            && done(&idds)
        {
            return Some(idds);
        }
        if Instant::now() >= deadline {
            return None;
        }
        std::thread::sleep(DISPLAY_POLL_INTERVAL);
    }
}
