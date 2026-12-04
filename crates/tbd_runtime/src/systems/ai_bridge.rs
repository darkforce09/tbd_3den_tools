//! System handling `ai_bridge.*` loopback server lifecycle, SQF RPC polling/completion,
//! live context updates, and `"Ask AI"` long-polling.

use crate::resources::WorldResources;
use crate::systems::{parse_params, to_json_val};
use serde_json::{Value, json};
use std::sync::Arc;
use tbd_protocol::messages::ai_bridge::{
    BridgeCompleteRequest, BridgeCompleteResponse, BridgeConfigureRequest, BridgePollResponse,
    BridgePushContextRequest, BridgePushContextResponse, BridgePushEventRequest,
    BridgePushEventResponse, EventsWaitRequest, SetExternalToolsRequest, SetExternalToolsResponse,
    ToolsChangedWaitRequest,
};
use tbd_protocol::{ErrorCode, ProtocolError};

/// Dispatches `ai_bridge.*` coordination commands.
pub fn dispatch(
    resources: &Arc<WorldResources>,
    action: &str,
    params: Value,
) -> Result<Value, ProtocolError> {
    match action {
        "configure" => {
            let req: BridgeConfigureRequest = parse_params("ai_bridge.configure", params)?;
            let (enabled, port) = resources.bridge_rpc.update_config(&req)?;
            let _ = resources.http_server.configure(
                resources,
                enabled,
                port,
                req.auto_port_fallback,
            )?;
            dispatch(resources, "status", json!({}))
        }
        "status" => {
            let (wname, wsize, tiles) = resources.terrain_world.read().summary();
            let snap = resources.bridge_rpc.status_snapshot(
                &resources.extension_version,
                &wname,
                wsize,
                tiles,
                resources.registered_subsystems(),
            );
            to_json_val(snap)
        }
        "poll" => {
            let job = resources.bridge_rpc.poll_next_job();
            to_json_val(BridgePollResponse { job })
        }
        "complete" => {
            let req: BridgeCompleteRequest = parse_params("ai_bridge.complete", params)?;
            let accepted = resources.bridge_rpc.complete_job(req);
            to_json_val(BridgeCompleteResponse { accepted })
        }
        "push_context" => {
            let req: BridgePushContextRequest = parse_params("ai_bridge.push_context", params)?;
            resources.bridge_rpc.push_context(req.context);
            to_json_val(BridgePushContextResponse { updated: true })
        }
        "push_event" => {
            let req: BridgePushEventRequest = parse_params("ai_bridge.push_event", params)?;
            let webhook = resources.bridge_rpc.webhook_url();
            let seq = resources.ask_events.push(req.event, webhook);
            to_json_val(BridgePushEventResponse { seq })
        }
        "wait_events" => {
            let req: EventsWaitRequest = parse_params("ai_bridge.wait_events", params)?;
            let res = resources.ask_events.wait(req.after_seq, req.timeout_ms);
            to_json_val(res)
        }
        "set_external_tools" => {
            let req: SetExternalToolsRequest =
                parse_params("ai_bridge.set_external_tools", params)?;
            let (revision, changed, rejected) = resources.external_tools.replace(req.tools);
            to_json_val(SetExternalToolsResponse {
                revision,
                changed,
                rejected,
            })
        }
        "list_external_tools" => to_json_val(resources.external_tools.snapshot()),
        "wait_tools_changed" => {
            let req: ToolsChangedWaitRequest =
                parse_params("ai_bridge.wait_tools_changed", params)?;
            to_json_val(
                resources
                    .external_tools
                    .wait_changed(req.since_revision, req.timeout_ms),
            )
        }
        other => Err(ProtocolError::new(
            ErrorCode::UnknownAction,
            format!("unknown ai_bridge action '{other}'"),
        )),
    }
}
