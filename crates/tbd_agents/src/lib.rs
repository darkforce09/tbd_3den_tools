//! Direct Agent Client Protocol (ACP) client host and computer-wide session discovery
//! for TBD 3den Tools.
//!
//! This crate firewalls `tokio`, `agent-client-protocol`, and `async-channel` behind the
//! synchronous [`AgentHostHandle`] consumed by `tbd_runtime`.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod acp;
pub mod discovery;
pub mod error;
pub mod runtime;
pub mod state;

#[cfg(test)]
mod tests;

pub use acp::provider_discovery::LaunchEnvironment;
pub use error::{AgentError, Result};
pub use runtime::AgentHostHandle;
pub use state::{AgentProviderKey, DiscoveredSessionRecord, LiveSessionRecord};
