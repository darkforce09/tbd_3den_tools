//! Pure data-oriented state, provider catalog definitions, live session records,
//! event ring, and typed hub commands.

pub mod agent_commands;
pub mod agent_events;
pub mod agent_provider;
pub mod discovered_session_state;
pub mod live_session_state;

pub use agent_commands::{ElicitationResponsePayload, HubCommand};
pub use agent_events::AgentEventRing;
pub use agent_provider::AgentProviderKey;
pub use discovered_session_state::{DiscoveredSessionRecord, RemoteSessionRecord};
pub use live_session_state::{LiveSessionRecord, ProviderHubStatus};
