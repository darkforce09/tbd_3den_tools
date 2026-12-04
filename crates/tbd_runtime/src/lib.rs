//! Pure-Rust ECS runtime orchestrating storage, terrain, mobility, Sweet Markers,
//! direct ACP agent hosting, loopback HTTP/MCP transport, and Arma 3 SQF RPC dispatch.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod dispatch;
pub mod error;
pub mod resources;
pub mod systems;
pub mod transport;

#[cfg(test)]
mod tests;

pub use dispatch::{DispatchOutcome, Runtime};
pub use error::{Result, RuntimeError};
pub use resources::{
    CallbackBridge, EXTENSION_CALLBACK_FUNCTION, EXTENSION_CALLBACK_NAME, EngineCallbackSink,
    WindowInputBridge, WindowInputSink, WorldResources,
};
pub use tbd_storage::DbConfig;
