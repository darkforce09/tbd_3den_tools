//! Persistent multiplexed ACP `Client` connection loop for one provider subprocess.

use crate::acp::permission_and_elicitation::{
    map_elicitation_request, map_elicitation_response, map_permission_request,
    map_permission_response,
};
use crate::acp::provider_hub::{HubLocalState, SharedHostState};
use crate::acp::session_lifecycle::{
    fork_session, list_remote_sessions, resume_session, start_session, stop_session,
};
use crate::acp::turn_dispatch::{cancel_turn, send_prompt, set_config_option, set_mode};
use crate::acp::wire_mapping::{map_capabilities, map_session_update};
use crate::state::{AgentProviderKey, ElicitationResponsePayload, HubCommand};
use agent_client_protocol::schema::ProtocolVersion;
use agent_client_protocol::v1::ConnectionTo;
use agent_client_protocol::v1::schema::{
    ClientCapabilities, ClientSessionCapabilities, CompleteElicitationNotification,
    CreateElicitationRequest, ElicitationCapabilities, ElicitationFormCapabilities,
    ElicitationUrlCapabilities, Implementation, InitializeRequest, RequestPermissionOutcome,
    RequestPermissionRequest, RequestPermissionResponse, SessionNotification,
};
use agent_client_protocol::{Agent, Client, ConnectTo, Error};
use async_channel::Receiver;
use parking_lot::Mutex;
use serde_json::json;
use std::path::PathBuf;
use std::sync::Arc;
use tbd_protocol::messages::agent_sessions::AgentSessionStatusDto;

/// Runs a persistent multiplexed ACP connection until `HubCommand::Shutdown`, channel close,
/// or transport disconnect.
pub(crate) async fn run_provider_connection(
    host: Arc<SharedHostState>,
    provider: AgentProviderKey,
    tbd_mcp_exe: Option<PathBuf>,
    transport: impl ConnectTo<Client> + 'static,
    commands: Receiver<HubCommand>,
) {
    let local = Arc::new(Mutex::new(HubLocalState::default()));

    let outcome = Client
        .v1()
        .name("tbd_3den_tools")
        .on_receive_notification(
            {
                let host = Arc::clone(&host);
                let local = Arc::clone(&local);
                async move |notif: SessionNotification, _cx| {
                    let acp_sid = notif.session_id.0.to_string();
                    let local_id = local.lock().local_id_for_acp(&acp_sid);
                    if let Some((kind, payload)) = map_session_update(notif.update) {
                        if kind == "mode_changed"
                            && let Some(id) = local_id
                            && let Some(mode) = payload.get("mode_id").and_then(|v| v.as_str())
                        {
                            host.update_session_mode(id, mode.to_string());
                        }
                        host.emit_event(local_id, kind, payload);
                    }
                    Ok(())
                }
            },
            agent_client_protocol::on_receive_notification!(),
        )
        .on_receive_notification(
            {
                let host = Arc::clone(&host);
                let local = Arc::clone(&local);
                async move |_notif: CompleteElicitationNotification, _cx| {
                    let cleared: Vec<u32> = local
                        .lock()
                        .pending_elicitations
                        .drain()
                        .map(|(id, _)| id)
                        .collect();
                    for id in cleared {
                        host.emit_event(Some(id), "elicitation_settled", json!({}));
                    }
                    Ok(())
                }
            },
            agent_client_protocol::on_receive_notification!(),
        )
        .on_receive_request(
            {
                let host = Arc::clone(&host);
                let local = Arc::clone(&local);
                async move |req: RequestPermissionRequest, responder, cx: ConnectionTo<Agent>| {
                    let acp_sid = req.session_id.0.to_string();
                    let local_id = local.lock().local_id_for_acp(&acp_sid);
                    let Some(id) = local_id else {
                        return responder.respond(RequestPermissionResponse::new(
                            RequestPermissionOutcome::Cancelled,
                        ));
                    };
                    let prompt = map_permission_request(id, &req);
                    let (tx, rx) = async_channel::bounded(1);
                    local.lock().pending_permissions.insert(id, tx);
                    host.set_pending_permission(id, Some(prompt.clone()));
                    host.emit_event(
                        Some(id),
                        "permission_requested",
                        serde_json::to_value(&prompt).unwrap_or_else(|_| json!({})),
                    );
                    let host_done = Arc::clone(&host);
                    cx.spawn(async move {
                        let chosen = rx.recv().await.ok().flatten();
                        host_done.set_pending_permission(id, None);
                        host_done.emit_event(
                            Some(id),
                            "permission_settled",
                            json!({ "option_id": chosen }),
                        );
                        responder.respond(map_permission_response(chosen))
                    })
                }
            },
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_request(
            {
                let host = Arc::clone(&host);
                let local = Arc::clone(&local);
                async move |req: CreateElicitationRequest, responder, cx: ConnectionTo<Agent>| {
                    let (acp_sid, payload) = map_elicitation_request(&req);
                    let local_id = acp_sid
                        .as_deref()
                        .and_then(|s| local.lock().local_id_for_acp(s));
                    let Some(id) = local_id else {
                        return responder
                            .respond(map_elicitation_response(ElicitationResponsePayload::Cancel));
                    };
                    let (tx, rx) = async_channel::bounded(1);
                    local.lock().pending_elicitations.insert(id, tx);
                    host.update_session_status(id, AgentSessionStatusDto::WaitingForUser);
                    host.emit_event(Some(id), "elicitation_requested", payload);
                    let host_done = Arc::clone(&host);
                    cx.spawn(async move {
                        let ans = rx
                            .recv()
                            .await
                            .unwrap_or(ElicitationResponsePayload::Cancel);
                        host_done.update_session_status(id, AgentSessionStatusDto::Busy);
                        host_done.emit_event(Some(id), "elicitation_settled", json!({}));
                        responder.respond(map_elicitation_response(ans))
                    })
                }
            },
            agent_client_protocol::on_receive_request!(),
        )
        .connect_with(transport, async |cx: ConnectionTo<Agent>| {
            drive_hub_loop(
                &host,
                provider,
                tbd_mcp_exe.as_deref(),
                &cx,
                &local,
                &commands,
            )
            .await
        })
        .await;

    let remaining_ids: Vec<u32> = local.lock().sessions.keys().copied().collect();
    for id in remaining_ids {
        host.mark_session_ended(id);
        host.emit_event(
            Some(id),
            "session_ended",
            json!({
                "reason": outcome.as_ref().err().map(ToString::to_string).unwrap_or_else(|| "hub_disconnected".to_string())
            }),
        );
    }
    host.mark_provider_disconnected(provider);
}

async fn drive_hub_loop(
    host: &Arc<SharedHostState>,
    provider: AgentProviderKey,
    tbd_mcp_exe: Option<&std::path::Path>,
    cx: &ConnectionTo<Agent>,
    local: &Arc<Mutex<HubLocalState>>,
    commands: &Receiver<HubCommand>,
) -> Result<(), Error> {
    let elicitation_caps = ElicitationCapabilities::new()
        .form(ElicitationFormCapabilities::default())
        .url(ElicitationUrlCapabilities::default());
    let init = cx
        .send_request(
            InitializeRequest::new(ProtocolVersion::V1)
                .client_capabilities(
                    ClientCapabilities::new()
                        .session(ClientSessionCapabilities::new())
                        .elicitation(elicitation_caps),
                )
                .client_info(Implementation::new(
                    "tbd_3den_tools",
                    env!("CARGO_PKG_VERSION"),
                )),
        )
        .block_task()
        .await?;

    let caps = map_capabilities(&init);
    local.lock().capabilities = caps.clone();
    host.mark_provider_connected(provider, caps);

    while let Ok(cmd) = commands.recv().await {
        match cmd {
            HubCommand::Shutdown => break,
            HubCommand::ListRemoteSessions { cwd } => {
                list_remote_sessions(host, provider, cwd, cx, local)?;
            }
            HubCommand::StartSession {
                live_session_id,
                cwd,
                auto_wire_mcp,
            } => {
                start_session(
                    host,
                    live_session_id,
                    cwd,
                    auto_wire_mcp,
                    tbd_mcp_exe,
                    cx,
                    local,
                )?;
            }
            HubCommand::ResumeSession {
                live_session_id,
                acp_session_id,
                cwd,
                auto_wire_mcp,
            } => {
                resume_session(
                    host,
                    live_session_id,
                    acp_session_id,
                    cwd,
                    auto_wire_mcp,
                    tbd_mcp_exe,
                    cx,
                    local,
                )?;
            }
            HubCommand::ForkSession {
                new_live_session_id,
                source_live_session_id,
                cursor_id,
            } => {
                fork_session(
                    host,
                    new_live_session_id,
                    source_live_session_id,
                    cursor_id,
                    tbd_mcp_exe,
                    cx,
                    local,
                )?;
            }
            HubCommand::SendPrompt {
                live_session_id,
                prompt,
            } => {
                send_prompt(host, live_session_id, prompt, cx, local)?;
            }
            HubCommand::CancelTurn { live_session_id } => {
                cancel_turn(live_session_id, cx, local)?;
            }
            HubCommand::SetMode {
                live_session_id,
                mode_id,
            } => {
                set_mode(host, live_session_id, mode_id, cx, local)?;
            }
            HubCommand::SetConfigOption {
                live_session_id,
                config_id,
                value,
            } => {
                set_config_option(host, live_session_id, config_id, value, cx, local)?;
            }
            HubCommand::AnswerPermission {
                live_session_id,
                option_id,
            } => {
                if let Some(tx) = local.lock().pending_permissions.remove(&live_session_id) {
                    let _ = tx.try_send(option_id);
                }
            }
            HubCommand::AnswerElicitation {
                live_session_id,
                response,
            } => {
                if let Some(tx) = local.lock().pending_elicitations.remove(&live_session_id) {
                    let _ = tx.try_send(response);
                }
            }
            HubCommand::StopSession { live_session_id } => {
                stop_session(host, live_session_id, cx, local)?;
            }
        }
    }
    Ok(())
}
