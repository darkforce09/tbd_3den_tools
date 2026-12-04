//! Request and response payloads for the `agents.*` direct ACP client host and
//! machine-wide local session discovery subsystem.

pub mod discovered_session;
pub mod live_session;
pub mod provider_catalog;
pub mod session_requests;

pub use discovered_session::{
    DiscoveredSessionDto, GetSessionTranscriptRequest, GetSessionTranscriptResponse,
    ListAgentSessionsRequest, ListAgentSessionsResponse, SessionDiscoveryScope, SessionSourceKind,
    TranscriptEntryDto,
};
pub use live_session::{
    AgentEventDto, AgentEventsPollRequest, AgentEventsPollResponse, AgentSessionStatusDto,
    LiveSessionSummaryDto, PermissionOptionDto, PermissionPromptDto,
};
pub use provider_catalog::{
    AgentProviderInfoDto, ListAgentProvidersRequest, ListAgentProvidersResponse,
    ProviderCapabilitiesDto,
};
pub use session_requests::{
    CancelAgentTurnRequest, CancelAgentTurnResponse, ForkAgentSessionRequest,
    RespondElicitationRequest, RespondPermissionRequest, ResumeAgentSessionRequest,
    SendAgentPromptRequest, SendAgentPromptResponse, SetAgentConfigRequest, SetAgentModeRequest,
    StartAgentSessionRequest, StartAgentSessionResponse, StopAgentSessionRequest,
    StopAgentSessionResponse,
};
