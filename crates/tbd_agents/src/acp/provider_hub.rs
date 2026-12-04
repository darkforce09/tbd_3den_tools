//! Shared host state and multiplexed per-provider warm hub registry.

use crate::acp::hub_connection::run_provider_connection;
use crate::acp::provider_discovery::{LaunchEnvironment, launch_agent, resolved_launch_command};
use crate::error::{AgentError, Result};
use crate::state::{
    AgentEventRing, AgentProviderKey, ElicitationResponsePayload, HubCommand, LiveSessionRecord,
    ProviderHubStatus, RemoteSessionRecord,
};
use agent_client_protocol::v1::schema::SessionId as AcpSessionId;
use async_channel::Sender;
use parking_lot::{Condvar, Mutex};
use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tbd_protocol::messages::agent_sessions::{
    AgentEventDto, AgentEventsPollResponse, AgentSessionStatusDto, LiveSessionSummaryDto,
    PermissionPromptDto, ProviderCapabilitiesDto,
};

/// Callback invoked whenever a new [`AgentEventDto`] is appended to the event ring.
pub type EventBroadcastHook = Arc<dyn Fn(&AgentEventDto) + Send + Sync>;

/// Per-hub local tracking table owned by one ACP provider connection.
#[derive(Default)]
pub(crate) struct HubLocalState {
    pub(crate) capabilities: ProviderCapabilitiesDto,
    pub(crate) sessions: HashMap<u32, HubSessionEntry>,
    pub(crate) acp_to_local: HashMap<String, u32>,
    pub(crate) pending_permissions: HashMap<u32, Sender<Option<String>>>,
    pub(crate) pending_elicitations: HashMap<u32, Sender<ElicitationResponsePayload>>,
}

/// Per-session tracking record inside one ACP provider hub.
pub(crate) struct HubSessionEntry {
    pub(crate) acp_id: AcpSessionId,
    pub(crate) cwd: PathBuf,
    pub(crate) working: bool,
    pub(crate) prompt_queue: Vec<String>,
}

impl HubLocalState {
    pub(crate) fn register(&mut self, local_id: u32, acp_id: AcpSessionId, cwd: PathBuf) {
        self.acp_to_local.insert(acp_id.0.to_string(), local_id);
        self.sessions.insert(
            local_id,
            HubSessionEntry {
                acp_id,
                cwd,
                working: false,
                prompt_queue: Vec::new(),
            },
        );
    }

    pub(crate) fn unregister(&mut self, local_id: u32) -> Option<AcpSessionId> {
        self.pending_permissions.remove(&local_id);
        self.pending_elicitations.remove(&local_id);
        self.sessions.remove(&local_id).map(|entry| {
            self.acp_to_local.remove(entry.acp_id.0.as_ref());
            entry.acp_id
        })
    }

    pub(crate) fn local_id_for_acp(&self, acp_sid: &str) -> Option<u32> {
        self.acp_to_local.get(acp_sid).copied()
    }

    pub(crate) fn get_acp_and_cwd(&self, local_id: u32) -> Option<(AcpSessionId, PathBuf)> {
        self.sessions
            .get(&local_id)
            .map(|e| (e.acp_id.clone(), e.cwd.clone()))
    }
}

/// Synchronized state shared between the synchronous [`crate::runtime::AgentHostHandle`]
/// and all asynchronous ACP provider hubs.
pub struct SharedHostState {
    inner: Mutex<HostStateInner>,
    event_cv: Condvar,
    broadcast: Mutex<Option<EventBroadcastHook>>,
}

#[derive(Default)]
struct HostStateInner {
    next_live_session_id: u32,
    live_sessions: HashMap<u32, LiveSessionRecord>,
    hub_statuses: HashMap<AgentProviderKey, ProviderHubStatus>,
    remote_sessions: HashMap<AgentProviderKey, Vec<RemoteSessionRecord>>,
    events: AgentEventRing,
}

impl Default for SharedHostState {
    fn default() -> Self {
        Self {
            inner: Mutex::new(HostStateInner::default()),
            event_cv: Condvar::new(),
            broadcast: Mutex::new(None),
        }
    }
}

impl SharedHostState {
    /// Installs an optional push callback triggered on every emitted [`AgentEventDto`].
    pub fn set_event_hook(&self, hook: Option<EventBroadcastHook>) {
        *self.broadcast.lock() = hook;
    }

    /// Allocates and registers a new live session in `Starting` state.
    pub fn allocate_live_session(
        &self,
        provider: AgentProviderKey,
        cwd: PathBuf,
        acp_session_id: Option<String>,
    ) -> LiveSessionRecord {
        let mut guard = self.inner.lock();
        guard.next_live_session_id = guard.next_live_session_id.saturating_add(1).max(1);
        let id = guard.next_live_session_id;
        let rec = LiveSessionRecord {
            live_session_id: id,
            provider,
            acp_session_id,
            cwd,
            status: AgentSessionStatusDto::Starting,
            current_mode: None,
            available_modes: Vec::new(),
            pending_permission: None,
        };
        guard.live_sessions.insert(id, rec.clone());
        rec
    }

    /// Looks up the provider owning `live_session_id`.
    pub fn provider_for_session(&self, live_session_id: u32) -> Result<AgentProviderKey> {
        self.inner
            .lock()
            .live_sessions
            .get(&live_session_id)
            .map(|r| r.provider)
            .ok_or(AgentError::SessionNotFound(live_session_id))
    }

    /// Returns a snapshot of one live session record if present.
    pub fn get_live_session(&self, live_session_id: u32) -> Option<LiveSessionRecord> {
        self.inner
            .lock()
            .live_sessions
            .get(&live_session_id)
            .cloned()
    }

    /// Returns all live session summaries sorted by `live_session_id`.
    pub fn live_session_summaries(&self) -> Vec<LiveSessionSummaryDto> {
        let guard = self.inner.lock();
        let mut list: Vec<LiveSessionSummaryDto> = guard
            .live_sessions
            .values()
            .map(LiveSessionRecord::to_dto)
            .collect();
        list.sort_by_key(|s| s.live_session_id);
        list
    }

    /// Returns a snapshot of connected provider hub statuses.
    pub fn hub_statuses(&self) -> HashMap<AgentProviderKey, ProviderHubStatus> {
        self.inner.lock().hub_statuses.clone()
    }

    /// Returns all cached remote ACP sessions across all providers.
    pub fn all_remote_sessions(&self) -> Vec<RemoteSessionRecord> {
        self.inner
            .lock()
            .remote_sessions
            .values()
            .flatten()
            .cloned()
            .collect()
    }

    /// Returns a map from `(provider_key, acp_session_id)` to active `live_session_id`.
    pub fn active_acp_session_map(&self) -> HashMap<(String, String), u32> {
        let guard = self.inner.lock();
        let mut map = HashMap::new();
        for rec in guard.live_sessions.values() {
            if rec.status != AgentSessionStatusDto::Ended
                && let Some(ref acp_id) = rec.acp_session_id
            {
                map.insert(
                    (rec.provider.as_str().to_string(), acp_id.clone()),
                    rec.live_session_id,
                );
            }
        }
        map
    }

    /// Polls or long-polls live agent events after `after_seq`.
    pub fn poll_events(
        &self,
        after_seq: u64,
        live_session_id: Option<u32>,
        timeout_ms: u64,
    ) -> AgentEventsPollResponse {
        let clamped_ms = timeout_ms.min(30_000);
        let deadline = Instant::now() + Duration::from_millis(clamped_ms);
        let mut guard = self.inner.lock();

        loop {
            let events = guard.events.events_after(after_seq, live_session_id);
            if !events.is_empty() || clamped_ms == 0 || Instant::now() >= deadline {
                let seq = guard.events.latest_seq();
                let mut live_sessions: Vec<LiveSessionSummaryDto> = guard
                    .live_sessions
                    .values()
                    .map(LiveSessionRecord::to_dto)
                    .collect();
                live_sessions.sort_by_key(|s| s.live_session_id);
                return AgentEventsPollResponse {
                    seq,
                    has_new: !events.is_empty(),
                    events,
                    live_sessions,
                };
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                continue;
            }
            self.event_cv.wait_for(&mut guard, remaining);
        }
    }

    pub(crate) fn mark_provider_connected(
        &self,
        provider: AgentProviderKey,
        capabilities: ProviderCapabilitiesDto,
    ) {
        self.inner.lock().hub_statuses.insert(
            provider,
            ProviderHubStatus {
                connected: true,
                capabilities,
            },
        );
    }

    pub(crate) fn mark_provider_disconnected(&self, provider: AgentProviderKey) {
        if let Some(st) = self.inner.lock().hub_statuses.get_mut(&provider) {
            st.connected = false;
        }
    }

    pub(crate) fn set_remote_sessions(
        &self,
        provider: AgentProviderKey,
        sessions: Vec<RemoteSessionRecord>,
    ) {
        self.inner.lock().remote_sessions.insert(provider, sessions);
    }

    pub(crate) fn mark_session_ready(
        &self,
        live_session_id: u32,
        acp_session_id: String,
        available_modes: Vec<String>,
        current_mode: Option<String>,
    ) {
        if let Some(rec) = self.inner.lock().live_sessions.get_mut(&live_session_id) {
            rec.acp_session_id = Some(acp_session_id);
            rec.available_modes = available_modes;
            rec.current_mode = current_mode;
            rec.status = AgentSessionStatusDto::Ready;
        }
    }

    pub(crate) fn update_session_status(
        &self,
        live_session_id: u32,
        status: AgentSessionStatusDto,
    ) {
        if let Some(rec) = self.inner.lock().live_sessions.get_mut(&live_session_id) {
            rec.status = status;
        }
    }

    pub(crate) fn update_session_mode(&self, live_session_id: u32, mode_id: String) {
        if let Some(rec) = self.inner.lock().live_sessions.get_mut(&live_session_id) {
            rec.current_mode = Some(mode_id);
        }
    }

    pub(crate) fn set_pending_permission(
        &self,
        live_session_id: u32,
        prompt: Option<PermissionPromptDto>,
    ) {
        if let Some(rec) = self.inner.lock().live_sessions.get_mut(&live_session_id) {
            rec.status = if prompt.is_some() {
                AgentSessionStatusDto::WaitingForUser
            } else {
                AgentSessionStatusDto::Busy
            };
            rec.pending_permission = prompt;
        }
    }

    pub(crate) fn mark_session_ended(&self, live_session_id: u32) {
        if let Some(rec) = self.inner.lock().live_sessions.get_mut(&live_session_id) {
            rec.status = AgentSessionStatusDto::Ended;
            rec.pending_permission = None;
        }
    }

    pub(crate) fn emit_event(&self, live_session_id: Option<u32>, kind: &str, payload: Value) {
        let ev = {
            let mut guard = self.inner.lock();
            let seq = guard.events.push(live_session_id, kind, payload.clone());
            self.event_cv.notify_all();
            AgentEventDto {
                seq,
                live_session_id,
                kind: kind.to_string(),
                payload,
            }
        };
        if let Some(hook) = self.broadcast.lock().clone() {
            hook(&ev);
        }
    }
}

/// Manages warm per-provider ACP subprocess hubs inside the dedicated `tokio` runtime.
pub struct ProviderHubRegistry {
    hubs: Mutex<HashMap<AgentProviderKey, Sender<HubCommand>>>,
    host: Arc<SharedHostState>,
    env: LaunchEnvironment,
}

impl ProviderHubRegistry {
    /// Creates a new registry bound to `host` and `env`.
    pub fn new(host: Arc<SharedHostState>, env: LaunchEnvironment) -> Self {
        Self {
            hubs: Mutex::new(HashMap::new()),
            host,
            env,
        }
    }

    /// Sends `cmd` to `provider`'s warm hub, spawning the ACP subprocess lazily on first use.
    pub fn send_or_spawn(
        &self,
        rt: &tokio::runtime::Handle,
        provider: AgentProviderKey,
        cmd: HubCommand,
    ) -> Result<()> {
        let tx = self.ensure_hub(rt, provider)?;
        tx.try_send(cmd).map_err(|e| {
            AgentError::Internal(format!(
                "failed to enqueue command for provider '{}': {e}",
                provider.as_str()
            ))
        })
    }

    /// Sends `cmd` only if `provider` already has an active hub (does not spawn a subprocess).
    pub fn try_send_if_connected(&self, provider: AgentProviderKey, cmd: HubCommand) -> bool {
        let tx = self.hubs.lock().get(&provider).cloned();
        match tx {
            Some(sender) => sender.try_send(cmd).is_ok(),
            None => false,
        }
    }

    /// Sends `HubCommand::Shutdown` to all active hubs.
    pub fn shutdown_all(&self) {
        let senders: Vec<Sender<HubCommand>> = self.hubs.lock().drain().map(|(_, s)| s).collect();
        for tx in senders {
            let _ = tx.try_send(HubCommand::Shutdown);
        }
    }

    fn ensure_hub(
        &self,
        rt: &tokio::runtime::Handle,
        provider: AgentProviderKey,
    ) -> Result<Sender<HubCommand>> {
        let mut guard = self.hubs.lock();
        if let Some(existing) = guard.get(&provider)
            && !existing.is_closed()
        {
            return Ok(existing.clone());
        }
        let command = resolved_launch_command(provider, &self.env);
        let transport = launch_agent(&command)?;
        let (tx, rx) = async_channel::bounded(128);
        let host = Arc::clone(&self.host);
        let tbd_mcp_exe = self.env.tbd_mcp_exe.clone();
        rt.spawn(async move {
            run_provider_connection(host, provider, tbd_mcp_exe, transport, rx).await;
        });
        guard.insert(provider, tx.clone());
        Ok(tx)
    }
}
