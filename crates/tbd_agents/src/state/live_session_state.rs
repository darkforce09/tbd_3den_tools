//! Live ACP session state and per-provider warm hub connection metadata.

use crate::state::agent_provider::AgentProviderKey;
use std::path::PathBuf;
use tbd_protocol::messages::agent_sessions::{
    AgentSessionStatusDto, LiveSessionSummaryDto, PermissionPromptDto, ProviderCapabilitiesDto,
};

/// Mutable runtime snapshot of one active ACP session hosted inside `tbd_agents`.
#[derive(Debug, Clone)]
pub struct LiveSessionRecord {
    /// Runtime-assigned live session identifier (`1, 2, ...`).
    pub live_session_id: u32,
    /// Owning ACP provider key.
    pub provider: AgentProviderKey,
    /// Provider-native ACP session ID once negotiated.
    pub acp_session_id: Option<String>,
    /// Working directory bound to this live session.
    pub cwd: PathBuf,
    /// Current lifecycle status.
    pub status: AgentSessionStatusDto,
    /// Active mode ID (e.g. `"plan"`, `"code"`), if known.
    pub current_mode: Option<String>,
    /// Available mode IDs reported by the provider.
    pub available_modes: Vec<String>,
    /// Pending permission prompt awaiting user response, if any.
    pub pending_permission: Option<PermissionPromptDto>,
}

impl LiveSessionRecord {
    /// Converts this internal record to its wire [`LiveSessionSummaryDto`].
    pub fn to_dto(&self) -> LiveSessionSummaryDto {
        LiveSessionSummaryDto {
            live_session_id: self.live_session_id,
            provider: self.provider.as_str().to_string(),
            acp_session_id: self.acp_session_id.clone(),
            cwd: self.cwd.display().to_string(),
            status: self.status,
            current_mode: self.current_mode.clone(),
            available_modes: self.available_modes.clone(),
            pending_permission: self.pending_permission.clone(),
        }
    }
}

/// Connection status and negotiated capabilities of a warm multiplexed provider hub.
#[derive(Debug, Clone, Default)]
pub struct ProviderHubStatus {
    /// `true` while the persistent ACP subprocess connection is alive.
    pub connected: bool,
    /// Negotiated ACP capabilities from `initialize`.
    pub capabilities: ProviderCapabilitiesDto,
}
