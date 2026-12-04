//! Safe native window input sink trait injected by `tbd_extension` for posting
//! keyboard and mouse events directly to the hosting Arma 3 process window.

use parking_lot::RwLock;
use std::sync::Arc;

/// Platform input sink implemented by `tbd_extension` (Win32 `PostMessageW` on Windows/Proton).
pub trait WindowInputSink: Send + Sync {
    /// Posts a key-down + key-up for Win32 virtual key code `vk` to this process's Arma 3 window.
    fn send_key(&self, vk: u16) -> Result<(), String>;

    /// Posts a left-click (or double-click) at client-area fraction `(x_frac, y_frac)` in `0.0..=1.0`.
    fn click_client_fraction(
        &self,
        x_frac: f64,
        y_frac: f64,
        double_click: bool,
    ) -> Result<(), String>;

    /// Captures the hosting Arma 3 window client area as tightly packed top-down RGBA bytes `(width, height, rgba)`.
    fn capture_rgba(&self) -> Result<(u32, u32, Vec<u8>), String>;
}

/// Thread-safe holder for the optional [`WindowInputSink`].
#[derive(Clone, Default)]
pub struct WindowInputBridge {
    sink: Arc<RwLock<Option<Arc<dyn WindowInputSink>>>>,
}

impl WindowInputBridge {
    /// Creates an unregistered [`WindowInputBridge`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers the active platform [`WindowInputSink`].
    pub fn register(&self, sink: Arc<dyn WindowInputSink>) {
        *self.sink.write() = Some(sink);
    }

    /// Posts a key-down + key-up event to this process's Arma 3 window.
    pub fn send_key(&self, vk: u16) -> Result<(), String> {
        let guard = self.sink.read();
        let Some(sink) = guard.as_ref() else {
            return Err("native window input sink is not registered".to_string());
        };
        sink.send_key(vk)
    }

    /// Posts a click or double-click at client-area fraction `(x_frac, y_frac)`.
    pub fn click_client_fraction(
        &self,
        x_frac: f64,
        y_frac: f64,
        double_click: bool,
    ) -> Result<(), String> {
        let guard = self.sink.read();
        let Some(sink) = guard.as_ref() else {
            return Err("native window input sink is not registered".to_string());
        };
        sink.click_client_fraction(x_frac, y_frac, double_click)
    }

    /// Captures the hosting Arma 3 window client area as top-down RGBA bytes `(width, height, rgba)`.
    pub fn capture_rgba(&self) -> Result<(u32, u32, Vec<u8>), String> {
        let guard = self.sink.read();
        let Some(sink) = guard.as_ref() else {
            return Err("native window input sink is not registered".to_string());
        };
        sink.capture_rgba()
    }
}
