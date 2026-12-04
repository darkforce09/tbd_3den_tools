//! Machine-wide local & remote session discovery and transcript DTOs
//! (`agents.list_sessions`, `agents.get_session_transcript`).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Scope filter for `agents.list_sessions`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SessionDiscoveryScope {
    /// Return sessions from anywhere on the computer (default).
    #[default]
    All,
    /// Restrict results to sessions matching the active mission/workspace directory.
    Workspace,
}

/// Origin of a discovered session entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SessionSourceKind {
    /// Reported live by an ACP provider via `session/list`.
    AcpRemote,
    /// Read from local on-disk agent logs (e.g. `~/.claude/projects`, `~/.codex/sessions`, `~/.gemini/tmp`).
    LocalLog,
    /// Matched in both ACP `session/list` and local on-disk logs.
    Both,
}

/// Summary of an existing agent session discovered on the computer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DiscoveredSessionDto {
    /// Provider key (`"claude"`, `"antigravity"`, `"gemini_cli"`, `"codex"`, `"opencode"`, `"goose"`, `"qwen"`).
    pub provider: String,
    /// Provider-native session identifier (pass to `agents.resume_session` or `agents.get_session_transcript`).
    pub session_id: String,
    /// Human-readable session title or opening prompt snippet.
    pub title: String,
    /// Working directory (`cwd`) recorded for this session, if known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    /// Session start timestamp (Unix seconds), if known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub started_at_epoch_s: Option<i64>,
    /// Last activity timestamp (Unix seconds), used for newest-first sorting.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at_epoch_s: Option<i64>,
    /// Approximate user/assistant message turn count.
    #[serde(default)]
    pub turn_count: usize,
    /// `true` when this session can be resumed directly over ACP.
    pub resumable: bool,
    /// Where this session record was discovered.
    pub source: SessionSourceKind,
    /// Active live session ID if currently attached in `tbd_agents`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live_session_id: Option<u32>,
}

/// Request parameters for `agents.list_sessions`.
///
/// Defaults to computer-wide discovery (`scope = "all"`), sorted newest first,
/// with optional filtering by provider, directory prefix, or search text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ListAgentSessionsRequest {
    /// Discovery scope (`"all"` across the computer by default, or `"workspace"`).
    #[serde(default)]
    pub scope: SessionDiscoveryScope,
    /// Optional provider key filter (for example `"claude"`, `"codex"`, `"gemini_cli"`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    /// Optional working-directory substring/prefix filter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cwd_filter: Option<String>,
    /// Optional case-insensitive text query matched against title, session ID, and `cwd`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// Maximum sessions to return (`1..=500`, default `50`).
    #[serde(default = "default_session_limit")]
    pub limit: usize,
    /// Zero-based pagination offset into the sorted result set (default `0`).
    #[serde(default)]
    pub offset: usize,
    /// Include local on-disk agent logs (`true` by default).
    #[serde(default = "default_true")]
    pub include_local_logs: bool,
    /// Include sessions reported by connected ACP hubs (`true` by default).
    #[serde(default = "default_true")]
    pub include_acp_remote: bool,
    /// Force a fresh scan instead of serving cached session summaries.
    #[serde(default)]
    pub refresh: bool,
}

impl Default for ListAgentSessionsRequest {
    fn default() -> Self {
        Self {
            scope: SessionDiscoveryScope::All,
            provider: None,
            cwd_filter: None,
            query: None,
            limit: default_session_limit(),
            offset: 0,
            include_local_logs: true,
            include_acp_remote: true,
            refresh: false,
        }
    }
}

/// Response payload for `agents.list_sessions`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ListAgentSessionsResponse {
    /// Total matching sessions before `offset`/`limit` pagination.
    pub total_matched: usize,
    /// Matching sessions ordered newest first.
    pub sessions: Vec<DiscoveredSessionDto>,
}

/// Single entry inside a session transcript returned by `agents.get_session_transcript`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TranscriptEntryDto {
    /// Speaker/entry role (`"user"`, `"assistant"`, `"tool_call"`, `"system"`).
    pub role: String,
    /// Text content or tool summary.
    pub text: String,
    /// Optional entry timestamp (Unix seconds).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timestamp_epoch_s: Option<i64>,
}

/// Request parameters for `agents.get_session_transcript`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct GetSessionTranscriptRequest {
    /// Provider key (`"claude"`, `"codex"`, `"gemini_cli"`, etc.).
    pub provider: String,
    /// Provider-native session identifier from [`DiscoveredSessionDto::session_id`].
    pub session_id: String,
    /// Maximum transcript entries to return (`1..=500`, default `100`).
    #[serde(default = "default_transcript_limit")]
    pub max_entries: usize,
}

/// Response payload for `agents.get_session_transcript`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct GetSessionTranscriptResponse {
    /// Discovered session metadata header.
    pub session: DiscoveredSessionDto,
    /// Ordered conversation/tool entries (truncated to `max_entries`).
    pub entries: Vec<TranscriptEntryDto>,
}

fn default_session_limit() -> usize {
    50
}

fn default_transcript_limit() -> usize {
    100
}

fn default_true() -> bool {
    true
}
