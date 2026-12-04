//! Dedicated background `tokio` runtime firewall and synchronous [`AgentHostHandle`].

pub mod agent_worker_host;

pub use agent_worker_host::AgentHostHandle;
