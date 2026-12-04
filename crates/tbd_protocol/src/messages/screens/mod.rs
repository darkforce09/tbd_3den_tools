//! Shared live-display reflection DTOs used by `menu.*`, `settings.*`, and the
//! `attributes.dialog` fallback so every screen subsystem reports controls the same way.

pub mod screen_snapshot;

pub use screen_snapshot::{ControlTarget, ScreenControl, ScreenSnapshot, SliderState, sqf_idc};
