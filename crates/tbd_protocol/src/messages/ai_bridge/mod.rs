//! Internal SQF <-> Rust coordination envelopes and `"Ask AI"` event stream types
//! for the `ai_bridge.*` subsystem.

pub mod ask_ai_events;
pub mod bridge_config;
pub mod bridge_rpc;
pub mod external_tools;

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
pub use external_tools::{
    EXTERNAL_TOOL_DEFAULT_TIMEOUT_S, EXTERNAL_TOOL_MAX_TIMEOUT_S, EXTERNAL_TOOL_NAME_MAX,
    EXTERNAL_TOOL_PREFIX, ExternalToolDescriptor, ExternalToolsResponse, InvokeExternalToolRequest,
    SetExternalToolsRequest, SetExternalToolsResponse, ToolsChangedWaitRequest,
    external_tool_method, is_valid_external_tool_name,
};
