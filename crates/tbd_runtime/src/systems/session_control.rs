//! System handling `session.status`, `session.control`, `session.eval_sqf`,
//! `session.read_rpt`, and `session.list_instances`.

use crate::resources::WorldResources;
use crate::resources::bridge_rpc_state::classify_session_mode;
use crate::systems::rpt_log_reader;
use crate::systems::{parse_params, to_json_val};
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream};
use std::time::Duration;
use tbd_protocol::messages::ai_bridge::BridgeStatusResponse;
use tbd_protocol::messages::session_control::{
    EvalSqfRequest, EvalSqfResponse, EvalSqfTarget, InstanceSummary, ListInstancesRequest,
    ListInstancesResponse, ReadRptRequest, SessionControlAction, SessionControlRequest,
    SessionControlResponse, SessionStatusRequest, SessionStatusResponse,
};
use tbd_protocol::{ErrorCode, ProtocolError, ResponseEnvelope};

/// Dispatches `session.*` requests.
pub fn dispatch(
    resources: &WorldResources,
    action: &str,
    params: Value,
) -> Result<Value, ProtocolError> {
    match action {
        "status" => {
            let _: SessionStatusRequest = parse_params("session.status", params)?;
            let ctx = resources.bridge_rpc.latest_context();
            let live = resources.bridge_rpc.is_eden_live();
            let mode = classify_session_mode(live, ctx.as_ref());
            let (tw, _, _) = resources.terrain_world.read().summary();
            let (
                world_name,
                mission_name,
                is_server,
                is_dedicated,
                is_multiplayer,
                has_interface,
                client_owner,
                active_display_idds,
            ) = match ctx {
                Some(c) => (
                    if c.world_name.is_empty() {
                        tw
                    } else {
                        c.world_name
                    },
                    c.mission_name,
                    c.is_server,
                    c.is_dedicated,
                    c.is_multiplayer,
                    c.has_interface,
                    c.client_owner,
                    c.active_display_idds,
                ),
                None => (tw, String::new(), false, false, false, false, 0, Vec::new()),
            };
            let rpt_path = resources
                .bridge_rpc
                .resolved_rpt_path()
                .map(|p| p.display().to_string());
            to_json_val(SessionStatusResponse {
                mode,
                instance_id: resources.bridge_rpc.instance_id(),
                pid: std::process::id(),
                port: resources.bridge_rpc.active_port(),
                world_name,
                mission_name,
                is_server,
                is_dedicated,
                is_multiplayer,
                has_interface,
                client_owner,
                active_display_idds,
                rpt_path,
                callback_registered: resources.callbacks.is_registered(),
                overlay_play_safeguard_active: resources.bridge_rpc.overlay_safeguard_active(),
            })
        }
        "control" => {
            let req: SessionControlRequest = parse_params("session.control", params)?;
            let action_name = match req.action {
                SessionControlAction::SaveMission => "save_mission",
                SessionControlAction::StartPreview => "start_preview",
                SessionControlAction::StartMpPreview => "start_mp_preview",
                SessionControlAction::EndMission => "end_mission",
            };
            let _ = resources.bridge_rpc.call_sqf(
                "session_control",
                json!({ "action": action_name }),
                Duration::from_secs(10),
            )?;
            to_json_val(SessionControlResponse {
                dispatched: true,
                message: format!("dispatched '{action_name}' to Arma 3"),
            })
        }
        "eval_sqf" => {
            let req: EvalSqfRequest = parse_params("session.eval_sqf", params)?;
            if req.code.trim().is_empty() {
                return Err(ProtocolError::new(
                    ErrorCode::InvalidArguments,
                    "session.eval_sqf 'code' must not be empty",
                ));
            }
            let target_str = match req.target {
                EvalSqfTarget::Local => "local",
                EvalSqfTarget::Server => "server",
                EvalSqfTarget::Global => "global",
            };
            let timeout = Duration::from_millis(req.timeout_ms.clamp(500, 30_000));
            let raw = resources.bridge_rpc.call_sqf(
                "eval_sqf",
                json!({
                    "code": req.code,
                    "target": target_str,
                }),
                timeout,
            )?;
            let resp: EvalSqfResponse = serde_json::from_value(raw).map_err(|e| {
                ProtocolError::new(
                    ErrorCode::InternalError,
                    format!("invalid eval_sqf response from SQF: {e}"),
                )
            })?;
            to_json_val(resp)
        }
        "read_rpt" => {
            let req: ReadRptRequest = parse_params("session.read_rpt", params)?;
            let resp = rpt_log_reader::read_instance_rpt(resources, &req)?;
            to_json_val(resp)
        }
        "list_instances" => {
            let req: ListInstancesRequest = parse_params("session.list_instances", params)?;
            let resp = probe_loopback_instances(&req);
            to_json_val(resp)
        }
        other => Err(ProtocolError::new(
            ErrorCode::UnknownAction,
            format!("unknown session action '{other}'"),
        )),
    }
}

/// Probes `127.0.0.1:start_port..start_port+count` via `GET /status` to discover all live instances.
pub fn probe_loopback_instances(req: &ListInstancesRequest) -> ListInstancesResponse {
    let count = req.count.clamp(1, 64);
    let mut instances = Vec::new();
    for offset in 0..count {
        let Some(port) = req.start_port.checked_add(offset) else {
            break;
        };
        if let Some(summary) = probe_single_instance(port) {
            instances.push(summary);
        }
    }
    ListInstancesResponse { instances }
}

fn probe_single_instance(port: u16) -> Option<InstanceSummary> {
    let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port);
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_millis(120)).ok()?;
    let _ = stream.set_read_timeout(Some(Duration::from_millis(250)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(150)));
    let req = format!(
        "GET /status HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAccept: application/json\r\nConnection: close\r\n\r\n"
    );
    stream.write_all(req.as_bytes()).ok()?;
    let mut buf = Vec::new();
    stream.read_to_end(&mut buf).ok()?;
    let text = String::from_utf8(buf).ok()?;
    let (_, body) = text.split_once("\r\n\r\n")?;
    let env: ResponseEnvelope = serde_json::from_str(body).ok()?;
    if !env.ok {
        return None;
    }
    let status: BridgeStatusResponse = serde_json::from_value(env.data?).ok()?;
    Some(InstanceSummary {
        port: status.port,
        pid: status.pid,
        instance_id: status.instance_id,
        mode: status.mode,
        world_name: status.world_name,
        mission_name: status.mission_name,
        is_server: status.is_server,
        is_multiplayer: status.is_multiplayer,
        client_owner: status.client_owner,
        active_display_idds: status.active_display_idds,
    })
}
