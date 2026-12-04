//! Top-level [`Runtime`] façade, static namespace dispatch, and `RVExtensionArgs` framing.

pub mod runtime_router;
pub mod rv_extension_framing;

pub use runtime_router::{Runtime, dispatch_direct};
pub use rv_extension_framing::DispatchOutcome;
