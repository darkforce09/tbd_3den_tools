//! Internal SQF <-> Rust coordination envelopes and `"Ask AI"` event stream types
//! for the `ai_bridge.*` subsystem.

pub mod ask_ai_events;
pub mod bridge_config;
pub mod bridge_rpc;

pub use ask_ai_events::{
    AskAiCursorContext, AskAiEvent, BridgePushEventRequest, BridgePushEventResponse,
    EventsWaitRequest, EventsWaitResponse, HoveredEntitySummary, LocalCoverSummary,
};
pub use bridge_config::{
    BridgeConfigureRequest, BridgeStatusResponse, DEFAULT_BRIDGE_PORT, DEFAULT_INSTANCE_PORT_SPAN,
};
pub use bridge_rpc::{
    BridgeCompleteRequest, BridgeCompleteResponse, BridgePollResponse, BridgePushContextRequest,
    BridgePushContextResponse, PendingSqfRpc,
};
