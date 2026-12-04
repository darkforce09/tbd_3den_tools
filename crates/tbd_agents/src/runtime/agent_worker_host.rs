//! Synchronous [`AgentHostHandle`] bridging `tbd_runtime` to the lazily initialized
//! background `tokio` runtime hosting warm multiplexed ACP provider hubs.

use crate::acp::provider_discovery::{LaunchEnvironment, discover_providers};
use crate::acp::provider_hub::{EventBroadcastHook, ProviderHubRegistry, SharedHostState};
use crate::discovery::{query_sessions, read_session_transcript};
use crate::error::{AgentError, Result};
use crate::state::{
    AgentProviderKey, DiscoveredSessionRecord, ElicitationResponsePayload, HubCommand,
};
use parking_lot::Mutex;
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::Arc;
use tbd_protocol::messages::agent_sessions::{
    AgentEventsPollRequest, AgentEventsPollResponse, CancelAgentTurnRequest,
    CancelAgentTurnResponse, ForkAgentSessionRequest, GetSessionTranscriptRequest,
    GetSessionTranscriptResponse, ListAgentProvidersRequest, ListAgentProvidersResponse,
    ListAgentSessionsRequest, ListAgentSessionsResponse, RespondElicitationRequest,
    RespondPermissionRequest, ResumeAgentSessionRequest, SendAgentPromptRequest,
    SendAgentPromptResponse, SetAgentConfigRequest, SetAgentModeRequest, StartAgentSessionRequest,
    StartAgentSessionResponse, StopAgentSessionRequest, StopAgentSessionResponse,
};
use tbd_storage::LogFingerprintCache;

struct LazyAsyncRuntime {
    handle: tokio::runtime::Handle,
    shutdown_tx: Option<tokio::sync::oneshot::Sender<()>>,
}

/// Thread-safe synchronous façade over all ACP provider hubs and computer-wide session discovery.
pub struct AgentHostHandle {
    env: LaunchEnvironment,
    host: Arc<SharedHostState>,
    hubs: ProviderHubRegistry,
    log_cache: Option<LogFingerprintCache>,
    last_discovered: Mutex<Vec<DiscoveredSessionRecord>>,
    async_rt: Mutex<Option<LazyAsyncRuntime>>,
}

impl AgentHostHandle {
    /// Creates a new [`AgentHostHandle`] without spawning any background threads or subprocesses
    /// until the first interactive ACP command is issued.
    pub fn new(env: LaunchEnvironment, log_cache: Option<LogFingerprintCache>) -> Self {
        let host = Arc::new(SharedHostState::default());
        let hubs = ProviderHubRegistry::new(Arc::clone(&host), env.clone());
        Self {
            env,
            host,
            hubs,
            log_cache,
            last_discovered: Mutex::new(Vec::new()),
            async_rt: Mutex::new(None),
        }
    }

    /// Registers an optional push hook called on every live [`tbd_protocol::messages::agent_sessions::AgentEventDto`].
    pub fn set_event_hook(&self, hook: Option<EventBroadcastHook>) {
        self.host.set_event_hook(hook);
    }

    /// Discovers installed ACP agent providers and attaches live hub connection capabilities.
    pub fn list_providers(&self, _req: &ListAgentProvidersRequest) -> ListAgentProvidersResponse {
        let statuses = self.host.hub_statuses();
        ListAgentProvidersResponse {
            providers: discover_providers(&self.env, &statuses),
        }
    }

    /// Lists existing sessions across the computer (default `scope = "all"`, sorted newest first).
    pub fn list_sessions(&self, req: &ListAgentSessionsRequest) -> ListAgentSessionsResponse {
        if req.include_acp_remote && req.refresh {
            let cwd = (req.scope
                == tbd_protocol::messages::agent_sessions::SessionDiscoveryScope::Workspace)
                .then(|| self.env.workspace_root.clone());
            for provider in AgentProviderKey::ALL {
                self.hubs.try_send_if_connected(
                    provider,
                    HubCommand::ListRemoteSessions { cwd: cwd.clone() },
                );
            }
        }

        let remote = self.host.all_remote_sessions();
        let active_map = self.host.active_acp_session_map();
        let (resp, merged) = query_sessions(
            self.env.home.as_deref(),
            &self.env.workspace_root,
            &remote,
            &active_map,
            self.log_cache.as_ref(),
            req,
        );
        *self.last_discovered.lock() = merged;
        resp
    }

    /// Reads conversation entries from a discovered session's local log file.
    pub fn get_session_transcript(
        &self,
        req: &GetSessionTranscriptRequest,
    ) -> Result<GetSessionTranscriptResponse> {
        let provider_key = AgentProviderKey::from_str(&req.provider)?;
        let provider_str = provider_key.as_str();

        let found = self
            .last_discovered
            .lock()
            .iter()
            .find(|r| r.provider == provider_str && r.session_id == req.session_id)
            .cloned();

        let record = match found {
            Some(rec) => rec,
            None => {
                let _ = self.list_sessions(&ListAgentSessionsRequest {
                    provider: Some(provider_str.to_string()),
                    limit: 500,
                    ..Default::default()
                });
                self.last_discovered
                    .lock()
                    .iter()
                    .find(|r| r.provider == provider_str && r.session_id == req.session_id)
                    .cloned()
                    .ok_or_else(|| AgentError::DiscoveredSessionNotFound {
                        provider: provider_str.to_string(),
                        session_id: req.session_id.clone(),
                    })?
            }
        };

        let live_id = self
            .host
            .active_acp_session_map()
            .get(&(record.provider.clone(), record.session_id.clone()))
            .copied();
        read_session_transcript(&record, live_id, req.max_entries)
    }

    /// Starts a new live ACP session on `req.provider` with automatic `tbd_mcp` wiring.
    pub fn start_session(
        &self,
        req: &StartAgentSessionRequest,
    ) -> Result<StartAgentSessionResponse> {
        let provider = AgentProviderKey::from_str(&req.provider)?;
        let cwd = req
            .cwd
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| self.env.workspace_root.clone());

        let rt = self.ensure_async_runtime()?;
        let rec = self.host.allocate_live_session(provider, cwd.clone(), None);
        self.hubs.send_or_spawn(
            &rt,
            provider,
            HubCommand::StartSession {
                live_session_id: rec.live_session_id,
                cwd,
                auto_wire_mcp: req.auto_wire_mcp,
            },
        )?;
        Ok(StartAgentSessionResponse {
            session: rec.to_dto(),
        })
    }

    /// Resumes/loads an existing provider-native session ID over ACP.
    pub fn resume_session(
        &self,
        req: &ResumeAgentSessionRequest,
    ) -> Result<StartAgentSessionResponse> {
        let provider = AgentProviderKey::from_str(&req.provider)?;
        if req.acp_session_id.trim().is_empty() {
            return Err(AgentError::InvalidArguments(
                "acp_session_id must be non-empty".into(),
            ));
        }
        let discovered_cwd = self
            .last_discovered
            .lock()
            .iter()
            .find(|r| r.provider == provider.as_str() && r.session_id == req.acp_session_id)
            .and_then(|r| r.cwd.clone())
            .map(PathBuf::from);
        let cwd = req
            .cwd
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .or(discovered_cwd)
            .unwrap_or_else(|| self.env.workspace_root.clone());

        let rt = self.ensure_async_runtime()?;
        let rec = self.host.allocate_live_session(
            provider,
            cwd.clone(),
            Some(req.acp_session_id.clone()),
        );
        self.hubs.send_or_spawn(
            &rt,
            provider,
            HubCommand::ResumeSession {
                live_session_id: rec.live_session_id,
                acp_session_id: req.acp_session_id.clone(),
                cwd,
                auto_wire_mcp: req.auto_wire_mcp,
            },
        )?;
        Ok(StartAgentSessionResponse {
            session: rec.to_dto(),
        })
    }

    /// Forks a live ACP session into a new child session.
    pub fn fork_session(&self, req: &ForkAgentSessionRequest) -> Result<StartAgentSessionResponse> {
        let source = self
            .host
            .get_live_session(req.live_session_id)
            .ok_or(AgentError::SessionNotFound(req.live_session_id))?;
        let rt = self.ensure_async_runtime()?;
        let child = self
            .host
            .allocate_live_session(source.provider, source.cwd.clone(), None);
        self.hubs.send_or_spawn(
            &rt,
            source.provider,
            HubCommand::ForkSession {
                new_live_session_id: child.live_session_id,
                source_live_session_id: req.live_session_id,
                cursor_id: req.cursor_id.clone(),
            },
        )?;
        Ok(StartAgentSessionResponse {
            session: child.to_dto(),
        })
    }

    /// Sends or queues a prompt turn on a live ACP session.
    pub fn send_prompt(
        &self,
        req: &SendAgentPromptRequest,
        final_prompt: String,
    ) -> Result<SendAgentPromptResponse> {
        if final_prompt.trim().is_empty() {
            return Err(AgentError::InvalidArguments(
                "prompt must be non-empty".into(),
            ));
        }
        let provider = self.host.provider_for_session(req.live_session_id)?;
        let rt = self.ensure_async_runtime()?;
        self.hubs.send_or_spawn(
            &rt,
            provider,
            HubCommand::SendPrompt {
                live_session_id: req.live_session_id,
                prompt: final_prompt,
            },
        )?;
        Ok(SendAgentPromptResponse { dispatched: true })
    }

    /// Cancels an active turn on a live ACP session.
    pub fn cancel_turn(&self, req: &CancelAgentTurnRequest) -> Result<CancelAgentTurnResponse> {
        let provider = self.host.provider_for_session(req.live_session_id)?;
        let rt = self.ensure_async_runtime()?;
        self.hubs.send_or_spawn(
            &rt,
            provider,
            HubCommand::CancelTurn {
                live_session_id: req.live_session_id,
            },
        )?;
        Ok(CancelAgentTurnResponse { cancelled: true })
    }

    /// Switches active mode on a live ACP session.
    pub fn set_mode(&self, req: &SetAgentModeRequest) -> Result<()> {
        let provider = self.host.provider_for_session(req.live_session_id)?;
        let rt = self.ensure_async_runtime()?;
        self.hubs.send_or_spawn(
            &rt,
            provider,
            HubCommand::SetMode {
                live_session_id: req.live_session_id,
                mode_id: req.mode_id.clone(),
            },
        )
    }

    /// Updates a configuration option on a live ACP session.
    pub fn set_config(&self, req: &SetAgentConfigRequest) -> Result<()> {
        let provider = self.host.provider_for_session(req.live_session_id)?;
        let rt = self.ensure_async_runtime()?;
        self.hubs.send_or_spawn(
            &rt,
            provider,
            HubCommand::SetConfigOption {
                live_session_id: req.live_session_id,
                config_id: req.config_id.clone(),
                value: req.value.clone(),
            },
        )
    }

    /// Answers a pending ACP permission prompt.
    pub fn respond_permission(&self, req: &RespondPermissionRequest) -> Result<()> {
        let provider = self.host.provider_for_session(req.live_session_id)?;
        let rt = self.ensure_async_runtime()?;
        self.hubs.send_or_spawn(
            &rt,
            provider,
            HubCommand::AnswerPermission {
                live_session_id: req.live_session_id,
                option_id: req.option_id.clone(),
            },
        )
    }

    /// Answers a pending ACP elicitation prompt.
    pub fn respond_elicitation(&self, req: &RespondElicitationRequest) -> Result<()> {
        let response = match req.action.trim().to_ascii_lowercase().as_str() {
            "accept" => ElicitationResponsePayload::Accept(req.content.clone()),
            "decline" => ElicitationResponsePayload::Decline,
            "cancel" => ElicitationResponsePayload::Cancel,
            other => {
                return Err(AgentError::InvalidArguments(format!(
                    "unsupported elicitation action '{other}' (expected accept, decline, or cancel)"
                )));
            }
        };
        let provider = self.host.provider_for_session(req.live_session_id)?;
        let rt = self.ensure_async_runtime()?;
        self.hubs.send_or_spawn(
            &rt,
            provider,
            HubCommand::AnswerElicitation {
                live_session_id: req.live_session_id,
                response,
            },
        )
    }

    /// Closes and detaches a live ACP session.
    pub fn stop_session(&self, req: &StopAgentSessionRequest) -> Result<StopAgentSessionResponse> {
        let provider = self.host.provider_for_session(req.live_session_id)?;
        let rt = self.ensure_async_runtime()?;
        self.hubs.send_or_spawn(
            &rt,
            provider,
            HubCommand::StopSession {
                live_session_id: req.live_session_id,
            },
        )?;
        Ok(StopAgentSessionResponse { stopped: true })
    }

    /// Polls or long-polls live ACP events (`agents.poll_events` / `agents.wait_events`).
    pub fn poll_events(&self, req: &AgentEventsPollRequest) -> AgentEventsPollResponse {
        self.host
            .poll_events(req.after_seq, req.live_session_id, req.timeout_ms)
    }

    /// Gracefully shuts down all warm provider hubs and the background `tokio` runtime.
    pub fn shutdown(&self) {
        self.hubs.shutdown_all();
        if let Some(mut rt) = self.async_rt.lock().take()
            && let Some(tx) = rt.shutdown_tx.take()
        {
            let _ = tx.send(());
        }
    }

    fn ensure_async_runtime(&self) -> Result<tokio::runtime::Handle> {
        let mut guard = self.async_rt.lock();
        if let Some(ref existing) = *guard {
            return Ok(existing.handle.clone());
        }

        let (ready_tx, ready_rx) = std::sync::mpsc::channel::<Result<LazyAsyncRuntime>>();
        std::thread::Builder::new()
            .name("tbd-agents-rt".to_string())
            .spawn(move || {
                let built = tokio::runtime::Builder::new_multi_thread()
                    .worker_threads(2)
                    .enable_all()
                    .build();
                match built {
                    Ok(rt) => {
                        let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel::<()>();
                        let handle = rt.handle().clone();
                        let _ = ready_tx.send(Ok(LazyAsyncRuntime {
                            handle,
                            shutdown_tx: Some(shutdown_tx),
                        }));
                        rt.block_on(async {
                            let _ = shutdown_rx.await;
                        });
                    }
                    Err(e) => {
                        let _ = ready_tx.send(Err(AgentError::Internal(format!(
                            "failed to start tokio runtime for tbd_agents: {e}"
                        ))));
                    }
                }
            })
            .map_err(|e| {
                AgentError::Internal(format!("failed to spawn tbd-agents-rt thread: {e}"))
            })?;

        let lazy = ready_rx.recv().map_err(|e| {
            AgentError::Internal(format!("tbd-agents-rt startup channel dropped: {e}"))
        })??;
        let handle = lazy.handle.clone();
        *guard = Some(lazy);
        Ok(handle)
    }
}

impl Drop for AgentHostHandle {
    fn drop(&mut self) {
        self.shutdown();
    }
}
