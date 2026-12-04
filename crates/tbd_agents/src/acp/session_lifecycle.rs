//! ACP session lifecycle operations on a warm multiplexed provider hub:
//! `list_sessions`, `new_session`, `load_session`/`resume_session`, `fork_session`, and `close_session`.

use crate::acp::mcp_auto_wire::{build_tbd_mcp_servers, read_project_mcp_json};
use crate::acp::provider_hub::{HubLocalState, SharedHostState};
use crate::acp::wire_mapping::{map_modes, map_remote_sessions};
use crate::state::AgentProviderKey;
use agent_client_protocol::v1::ConnectionTo;
use agent_client_protocol::v1::schema::{
    CloseSessionRequest, CursorId, ForkSessionRequest, ListSessionsRequest, LoadSessionRequest,
    NewSessionRequest, ResumeSessionRequest, SessionId as AcpSessionId,
};
use agent_client_protocol::{Agent, Error};
use parking_lot::Mutex;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tbd_protocol::messages::agent_sessions::AgentSessionStatusDto;

/// Requests remote session metadata via ACP `session/list` if the provider advertises it.
pub(crate) fn list_remote_sessions(
    host: &Arc<SharedHostState>,
    provider: AgentProviderKey,
    cwd: Option<PathBuf>,
    cx: &ConnectionTo<Agent>,
    local: &Arc<Mutex<HubLocalState>>,
) -> Result<(), Error> {
    if !local.lock().capabilities.list_sessions {
        return Ok(());
    }
    let mut req = ListSessionsRequest::new();
    if let Some(dir) = cwd {
        req = req.cwd(dir);
    }
    let host = Arc::clone(host);
    let cx2 = cx.clone();
    cx.spawn(async move {
        if let Ok(resp) = cx2.send_request(req).block_task().await {
            let mapped = map_remote_sessions(provider, resp.sessions);
            let count = mapped.len();
            host.set_remote_sessions(provider, mapped);
            host.emit_event(
                None,
                "sessions_refreshed",
                json!({ "provider": provider.as_str(), "remote_count": count }),
            );
        }
        Ok(())
    })
}

/// Starts a fresh ACP session (`session/new`) with optional automatic `tbd_mcp` injection.
pub(crate) fn start_session(
    host: &Arc<SharedHostState>,
    live_session_id: u32,
    cwd: PathBuf,
    auto_wire_mcp: bool,
    tbd_mcp_exe: Option<&Path>,
    cx: &ConnectionTo<Agent>,
    local: &Arc<Mutex<HubLocalState>>,
) -> Result<(), Error> {
    let project_cfg = read_project_mcp_json(&cwd);
    let mcp_servers = build_tbd_mcp_servers(tbd_mcp_exe, project_cfg.as_deref(), auto_wire_mcp);
    let req = NewSessionRequest::new(cwd.clone()).mcp_servers(mcp_servers);

    let host = Arc::clone(host);
    let local = Arc::clone(local);
    let cx2 = cx.clone();
    cx.spawn(async move {
        match cx2.send_request(req).block_task().await {
            Ok(resp) => {
                let acp_id = resp.session_id.0.to_string();
                let (modes, current_mode) = map_modes(resp.modes);
                local
                    .lock()
                    .register(live_session_id, resp.session_id.clone(), cwd);
                host.mark_session_ready(
                    live_session_id,
                    acp_id.clone(),
                    modes.clone(),
                    current_mode.clone(),
                );
                host.emit_event(
                    Some(live_session_id),
                    "session_ready",
                    json!({
                        "acp_session_id": acp_id,
                        "current_mode": current_mode,
                        "available_modes": modes,
                    }),
                );
            }
            Err(err) => {
                host.mark_session_ended(live_session_id);
                host.emit_event(
                    Some(live_session_id),
                    "session_ended",
                    json!({ "reason": err.to_string() }),
                );
            }
        }
        Ok(())
    })
}

/// Resumes or loads an existing provider-native session ID (`session/load` or `session/resume`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn resume_session(
    host: &Arc<SharedHostState>,
    live_session_id: u32,
    acp_session_id: String,
    cwd: PathBuf,
    auto_wire_mcp: bool,
    tbd_mcp_exe: Option<&Path>,
    cx: &ConnectionTo<Agent>,
    local: &Arc<Mutex<HubLocalState>>,
) -> Result<(), Error> {
    let wire_id = AcpSessionId::new(acp_session_id.clone());
    let supports_load = {
        let mut guard = local.lock();
        guard.register(live_session_id, wire_id.clone(), cwd.clone());
        guard.capabilities.load_session
    };
    let project_cfg = read_project_mcp_json(&cwd);
    let mcp_servers = build_tbd_mcp_servers(tbd_mcp_exe, project_cfg.as_deref(), auto_wire_mcp);

    let host = Arc::clone(host);
    let local = Arc::clone(local);
    let cx2 = cx.clone();
    cx.spawn(async move {
        let outcome = if supports_load {
            let req = LoadSessionRequest::new(wire_id, cwd).mcp_servers(mcp_servers);
            cx2.send_request(req).block_task().await.map(|r| r.modes)
        } else {
            let req = ResumeSessionRequest::new(wire_id, cwd).mcp_servers(mcp_servers);
            cx2.send_request(req).block_task().await.map(|r| r.modes)
        };
        match outcome {
            Ok(modes_raw) => {
                let (modes, current_mode) = map_modes(modes_raw);
                host.mark_session_ready(
                    live_session_id,
                    acp_session_id.clone(),
                    modes.clone(),
                    current_mode.clone(),
                );
                host.emit_event(
                    Some(live_session_id),
                    "session_ready",
                    json!({
                        "acp_session_id": acp_session_id,
                        "resumed": true,
                        "current_mode": current_mode,
                        "available_modes": modes,
                    }),
                );
            }
            Err(err) => {
                local.lock().unregister(live_session_id);
                host.mark_session_ended(live_session_id);
                host.emit_event(
                    Some(live_session_id),
                    "session_ended",
                    json!({ "reason": err.to_string() }),
                );
            }
        }
        Ok(())
    })
}

/// Forks a live session into `new_live_session_id` via ACP `session/fork`.
pub(crate) fn fork_session(
    host: &Arc<SharedHostState>,
    new_live_session_id: u32,
    source_live_session_id: u32,
    cursor_id: Option<String>,
    tbd_mcp_exe: Option<&Path>,
    cx: &ConnectionTo<Agent>,
    local: &Arc<Mutex<HubLocalState>>,
) -> Result<(), Error> {
    let source_info = local.lock().get_acp_and_cwd(source_live_session_id);
    let Some((source_acp_id, cwd)) = source_info else {
        host.mark_session_ended(new_live_session_id);
        host.emit_event(
            Some(new_live_session_id),
            "session_ended",
            json!({ "reason": "source session is not attached" }),
        );
        return Ok(());
    };
    let project_cfg = read_project_mcp_json(&cwd);
    let mcp_servers = build_tbd_mcp_servers(tbd_mcp_exe, project_cfg.as_deref(), true);
    let mut req = ForkSessionRequest::new(source_acp_id, cwd.clone()).mcp_servers(mcp_servers);
    if let Some(cursor) = cursor_id {
        req = req.cursor_id(CursorId::new(cursor));
    }

    let host = Arc::clone(host);
    let local = Arc::clone(local);
    let cx2 = cx.clone();
    cx.spawn(async move {
        match cx2.send_request(req).block_task().await {
            Ok(resp) => {
                let acp_id = resp.session_id.0.to_string();
                let (modes, current_mode) = map_modes(resp.modes);
                local
                    .lock()
                    .register(new_live_session_id, resp.session_id.clone(), cwd);
                host.mark_session_ready(
                    new_live_session_id,
                    acp_id.clone(),
                    modes.clone(),
                    current_mode.clone(),
                );
                host.emit_event(
                    Some(new_live_session_id),
                    "session_ready",
                    json!({
                        "acp_session_id": acp_id,
                        "forked_from": source_live_session_id,
                        "current_mode": current_mode,
                        "available_modes": modes,
                    }),
                );
            }
            Err(err) => {
                host.mark_session_ended(new_live_session_id);
                host.emit_event(
                    Some(new_live_session_id),
                    "session_ended",
                    json!({ "reason": err.to_string() }),
                );
            }
        }
        Ok(())
    })
}

/// Closes and detaches `live_session_id` via ACP `session/close`.
pub(crate) fn stop_session(
    host: &Arc<SharedHostState>,
    live_session_id: u32,
    cx: &ConnectionTo<Agent>,
    local: &Arc<Mutex<HubLocalState>>,
) -> Result<(), Error> {
    let acp_id = local.lock().unregister(live_session_id);
    host.update_session_status(live_session_id, AgentSessionStatusDto::Ended);
    host.emit_event(
        Some(live_session_id),
        "session_ended",
        json!({ "reason": "stopped" }),
    );
    if let Some(acp_id) = acp_id {
        let cx2 = cx.clone();
        cx.spawn(async move {
            let _ = cx2
                .send_request(CloseSessionRequest::new(acp_id))
                .block_task()
                .await;
            Ok(())
        })?;
    }
    Ok(())
}
