//! Unit tests for `CallbackBridge` structured `CallbackEnvelope` emission.

use crate::resources::{
    CallbackBridge, EXTENSION_CALLBACK_FUNCTION, EXTENSION_CALLBACK_NAME, EngineCallbackSink,
};
use parking_lot::Mutex;
use serde_json::json;
use std::sync::Arc;
use tbd_protocol::CallbackEnvelope;

#[derive(Default)]
struct RecordingSink {
    events: Mutex<Vec<(String, String, String)>>,
}

impl EngineCallbackSink for RecordingSink {
    fn emit(&self, name: &str, function: &str, data: &str) -> Result<i32, String> {
        self.events
            .lock()
            .push((name.to_string(), function.to_string(), data.to_string()));
        Ok(0)
    }
}

#[test]
fn emits_structured_callback_envelope_when_registered() {
    let bridge = CallbackBridge::new();
    assert!(!bridge.is_registered());
    assert!(bridge.send_event("core.ready", json!({}), None).is_err());

    let sink = Arc::new(RecordingSink::default());
    bridge.register(sink.clone());
    assert!(bridge.is_registered());

    let rc = bridge
        .send_event(
            "ai_bridge.ping",
            json!({"world": "Altis"}),
            Some("req_7".into()),
        )
        .expect("callback emission must succeed");
    assert_eq!(rc, 0);

    let recorded = sink.events.lock();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].0, EXTENSION_CALLBACK_NAME);
    assert_eq!(recorded[0].1, EXTENSION_CALLBACK_FUNCTION);

    let parsed: CallbackEnvelope =
        serde_json::from_str(&recorded[0].2).expect("callback payload must be valid JSON");
    assert_eq!(parsed.event, "ai_bridge.ping");
    assert_eq!(parsed.request_id.as_deref(), Some("req_7"));
    assert_eq!(parsed.data["world"], "Altis");
}
