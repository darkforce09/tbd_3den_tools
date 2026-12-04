//! ECS-style shared world resources owned by [`WorldResources`].

pub mod agent_host_state;
pub mod ask_ai_event_ring;
pub mod bridge_rpc_state;
pub mod chunk_transfer_store;
pub mod engine_callbacks;
pub mod env_config;
pub mod external_tool_registry;
pub mod window_input;
pub mod world_resources;

pub use ask_ai_event_ring::AskAiEventRing;
pub use bridge_rpc_state::BridgeRpcState;
pub use chunk_transfer_store::{ChunkTransferStore, MAX_CACHED_TRANSFERS};
pub use engine_callbacks::{
    CallbackBridge, EXTENSION_CALLBACK_FUNCTION, EXTENSION_CALLBACK_NAME, EngineCallbackSink,
};
pub use env_config::load_agent_launch_env;
pub use external_tool_registry::ExternalToolRegistry;
pub use window_input::{WindowInputBridge, WindowInputSink};
pub use world_resources::WorldResources;
