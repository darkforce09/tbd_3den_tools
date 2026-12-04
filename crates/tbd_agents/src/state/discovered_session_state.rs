//! Discovered local-log and remote-ACP session metadata records.

use crate::state::agent_provider::AgentProviderKey;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tbd_protocol::messages::agent_sessions::{DiscoveredSessionDto, SessionSourceKind};

/// Internal record for an existing session found on disk (local logs) or over ACP (`session/list`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredSessionRecord {
    /// Provider key string (`"claude"`, `"codex"`, `"gemini_cli"`, etc.).
    pub provider: String,
    /// Provider-native session identifier.
    pub session_id: String,
    /// Human-readable session title or opening prompt snippet.
    pub title: String,
    /// Recorded working directory (`cwd`), if present.
    pub cwd: Option<String>,
    /// Session start timestamp (Unix seconds), if known.
    pub started_at_epoch_s: Option<i64>,
    /// Last activity timestamp (Unix seconds), used for newest-first sorting.
    pub updated_at_epoch_s: Option<i64>,
    /// Approximate user/assistant message turn count.
    pub turn_count: usize,
    /// `true` when this session can be resumed directly via ACP.
    pub resumable: bool,
    /// Discovery origin (`LocalLog`, `AcpRemote`, or `Both`).
    pub source: SessionSourceKind,
    /// Local log file path when discovered on disk (used for `get_session_transcript`).
    #[serde(default)]
    pub log_path: Option<PathBuf>,
}

impl DiscoveredSessionRecord {
    /// Converts this record to its wire [`DiscoveredSessionDto`], attaching `live_session_id` if active.
    pub fn to_dto(&self, live_session_id: Option<u32>) -> DiscoveredSessionDto {
        DiscoveredSessionDto {
            provider: self.provider.clone(),
            session_id: self.session_id.clone(),
            title: self.title.clone(),
            cwd: self.cwd.clone(),
            started_at_epoch_s: self.started_at_epoch_s,
            updated_at_epoch_s: self.updated_at_epoch_s,
            turn_count: self.turn_count,
            resumable: self.resumable,
            source: self.source,
            live_session_id,
        }
    }
}

/// Lightweight record emitted by a connected ACP provider in response to `session/list`.
#[derive(Debug, Clone)]
pub struct RemoteSessionRecord {
    /// Owning provider key.
    pub provider: AgentProviderKey,
    /// Provider-native ACP session ID.
    pub session_id: String,
    /// Title reported by the provider.
    pub title: String,
    /// Working directory reported by the provider.
    pub cwd: Option<String>,
    /// Last activity timestamp (Unix seconds), if parseable.
    pub updated_at_epoch_s: Option<i64>,
}
