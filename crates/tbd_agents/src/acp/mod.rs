//! Strata-style Agent Client Protocol (ACP) provider discovery, MCP auto-wiring,
//! wire mapping, permission/elicitation handshakes, and warm multiplexed provider hubs.

pub mod hub_connection;
pub mod mcp_auto_wire;
pub mod permission_and_elicitation;
pub mod provider_discovery;
pub mod provider_hub;
pub mod session_lifecycle;
pub mod turn_dispatch;
pub mod wire_mapping;

pub use mcp_auto_wire::build_tbd_mcp_servers;
pub use provider_discovery::{LaunchEnvironment, discover_providers, resolved_launch_command};
pub use provider_hub::ProviderHubRegistry;
