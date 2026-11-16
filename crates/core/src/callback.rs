//! Thread-safe abstraction over Arma 3's `RVExtensionRegisterCallback` hook.

use parking_lot::RwLock;
use serde_json::Value;
use std::sync::Arc;
use tbd_protocol::CallbackEnvelope;

/// Extension identifier passed as the `name` parameter to Arma 3's `ExtensionCallback` event.
pub const EXTENSION_CALLBACK_NAME: &str = "tbd_3den_tools";

/// Function tag passed as the `function` parameter to Arma 3's `ExtensionCallback` event.
pub const EXTENSION_CALLBACK_FUNCTION: &str = "dispatch";

/// Sink invoked when Rust pushes an asynchronous event into the Arma 3 engine.
pub trait EngineCallbackSink: Send + Sync {
    /// Emits `(name, function, data)` to the host engine and returns the engine status code.
    fn emit(&self, name: &str, function: &str, data: &str) -> Result<i32, String>;
}

/// Thread-safe holder for the active [`EngineCallbackSink`].
#[derive(Default, Clone)]
pub struct CallbackBridge {
    sink: Arc<RwLock<Option<Arc<dyn EngineCallbackSink>>>>,
}

impl CallbackBridge {
    /// Creates an unregistered callback bridge.
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers or replaces the active engine callback sink.
    pub fn register(&self, sink: Arc<dyn EngineCallbackSink>) {
        *self.sink.write() = Some(sink);
    }

    /// Returns `true` once the host engine has registered a callback sink.
    pub fn is_registered(&self) -> bool {
        self.sink.read().is_some()
    }

    /// Serializes a [`CallbackEnvelope`] and pushes it through the registered sink.
    pub fn send_event(
        &self,
        event: impl Into<String>,
        data: Value,
        request_id: Option<String>,
    ) -> Result<i32, String> {
        let guard = self.sink.read();
        let sink = guard
            .as_ref()
            .ok_or_else(|| "engine callback is not registered".to_string())?;
        let envelope = CallbackEnvelope::new(event, data, request_id);
        let payload =
            serde_json::to_string(&envelope).map_err(|e| format!("callback JSON error: {e}"))?;
        sink.emit(
            EXTENSION_CALLBACK_NAME,
            EXTENSION_CALLBACK_FUNCTION,
            &payload,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use parking_lot::Mutex;
    use serde_json::json;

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
}
