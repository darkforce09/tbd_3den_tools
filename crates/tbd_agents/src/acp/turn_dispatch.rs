//! ACP turn dispatch: prompt sending with queueing, turn cancellation, mode switching,
//! and config option updates.

use crate::acp::provider_hub::{HubLocalState, SharedHostState};
use crate::acp::wire_mapping::{map_config_value, map_stop_reason};
use agent_client_protocol::v1::ConnectionTo;
use agent_client_protocol::v1::schema::{
    CancelNotification, ContentBlock, PromptRequest, SessionConfigId, SessionId as AcpSessionId,
    SetSessionConfigOptionRequest, SetSessionModeRequest, TextContent,
};
use agent_client_protocol::{Agent, Error};
use parking_lot::Mutex;
use serde_json::{Value, json};
use std::sync::Arc;
use tbd_protocol::messages::agent_sessions::AgentSessionStatusDto;

/// Sends a prompt immediately if idle, or queues it behind the currently executing turn.
pub(crate) fn send_prompt(
    host: &Arc<SharedHostState>,
    live_session_id: u32,
    prompt: String,
    cx: &ConnectionTo<Agent>,
    local: &Arc<Mutex<HubLocalState>>,
) -> Result<(), Error> {
    let acp_id = {
        let mut guard = local.lock();
        let Some(entry) = guard.sessions.get_mut(&live_session_id) else {
            return Ok(());
        };
        if entry.working {
            entry.prompt_queue.push(prompt);
            return Ok(());
        }
        entry.working = true;
        entry.acp_id.clone()
    };
    launch_prompt_turn(host, live_session_id, acp_id, prompt, cx, local)
}

fn launch_prompt_turn(
    host: &Arc<SharedHostState>,
    live_session_id: u32,
    acp_id: AcpSessionId,
    prompt: String,
    cx: &ConnectionTo<Agent>,
    local: &Arc<Mutex<HubLocalState>>,
) -> Result<(), Error> {
    host.update_session_status(live_session_id, AgentSessionStatusDto::Busy);
    let blocks = vec![ContentBlock::Text(TextContent::new(prompt))];
    let req = PromptRequest::new(acp_id.clone(), blocks);

    let host = Arc::clone(host);
    let local = Arc::clone(local);
    let cx2 = cx.clone();
    cx.spawn(async move {
        let stop_note = match cx2.send_request(req).block_task().await {
            Ok(resp) => map_stop_reason(resp.stop_reason),
            Err(err) => Some(err.to_string()),
        };
        host.emit_event(
            Some(live_session_id),
            "turn_complete",
            json!({ "stop_reason": stop_note }),
        );

        let next_prompt = {
            let mut guard = local.lock();
            match guard.sessions.get_mut(&live_session_id) {
                Some(entry) if stop_note.is_none() && !entry.prompt_queue.is_empty() => {
                    Some(entry.prompt_queue.remove(0))
                }
                Some(entry) => {
                    entry.working = false;
                    None
                }
                None => None,
            }
        };

        if let Some(next) = next_prompt {
            let _ = launch_prompt_turn(&host, live_session_id, acp_id, next, &cx2, &local);
        } else {
            host.update_session_status(live_session_id, AgentSessionStatusDto::Ready);
        }
        Ok(())
    })
}

/// Cancels any active prompt turn and clears pending permissions/elicitations on `live_session_id`.
pub(crate) fn cancel_turn(
    live_session_id: u32,
    cx: &ConnectionTo<Agent>,
    local: &Arc<Mutex<HubLocalState>>,
) -> Result<(), Error> {
    let acp_id = {
        let mut guard = local.lock();
        if let Some(tx) = guard.pending_permissions.remove(&live_session_id) {
            let _ = tx.try_send(None);
        }
        if let Some(tx) = guard.pending_elicitations.remove(&live_session_id) {
            let _ = tx.try_send(crate::state::ElicitationResponsePayload::Cancel);
        }
        guard
            .sessions
            .get(&live_session_id)
            .map(|e| e.acp_id.clone())
    };
    if let Some(acp_id) = acp_id {
        cx.send_notification(CancelNotification::new(acp_id))?;
    }
    Ok(())
}

/// Switches active ACP session mode (`session/set_mode`).
pub(crate) fn set_mode(
    host: &Arc<SharedHostState>,
    live_session_id: u32,
    mode_id: String,
    cx: &ConnectionTo<Agent>,
    local: &Arc<Mutex<HubLocalState>>,
) -> Result<(), Error> {
    let Some(acp_id) = local
        .lock()
        .sessions
        .get(&live_session_id)
        .map(|e| e.acp_id.clone())
    else {
        return Ok(());
    };
    let req = SetSessionModeRequest::new(acp_id, mode_id.clone());
    let host = Arc::clone(host);
    let cx2 = cx.clone();
    cx.spawn(async move {
        if cx2.send_request(req).block_task().await.is_ok() {
            host.update_session_mode(live_session_id, mode_id.clone());
            host.emit_event(
                Some(live_session_id),
                "mode_changed",
                json!({ "mode_id": mode_id }),
            );
        }
        Ok(())
    })
}

/// Updates an ACP session configuration option (`session/set_config_option`).
pub(crate) fn set_config_option(
    host: &Arc<SharedHostState>,
    live_session_id: u32,
    config_id: String,
    value: Value,
    cx: &ConnectionTo<Agent>,
    local: &Arc<Mutex<HubLocalState>>,
) -> Result<(), Error> {
    let Some(acp_id) = local
        .lock()
        .sessions
        .get(&live_session_id)
        .map(|e| e.acp_id.clone())
    else {
        return Ok(());
    };
    let req = SetSessionConfigOptionRequest::new(
        acp_id,
        SessionConfigId::new(config_id.clone()),
        map_config_value(value.clone()),
    );
    let host = Arc::clone(host);
    let cx2 = cx.clone();
    cx.spawn(async move {
        if cx2.send_request(req).block_task().await.is_ok() {
            host.emit_event(
                Some(live_session_id),
                "config_changed",
                json!({ "config_id": config_id, "value": value }),
            );
        }
        Ok(())
    })
}
