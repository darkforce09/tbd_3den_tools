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
