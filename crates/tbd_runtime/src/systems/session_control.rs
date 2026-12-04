//! System handling `session.status` and `session.control` (scenario save/preview lifecycle).

use crate::resources::WorldResources;
use crate::systems::{parse_params, to_json_val};
use serde_json::{Value, json};
use std::time::Duration;
use tbd_protocol::messages::session_control::{
    SessionControlAction, SessionControlRequest, SessionControlResponse, SessionMode,
    SessionStatusRequest, SessionStatusResponse,
};
use tbd_protocol::{ErrorCode, ProtocolError};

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
            let mode = match (live, ctx.as_ref()) {
                (false, None) => SessionMode::Disconnected,
                (_, Some(c)) if c.is_preview => SessionMode::MissionPreview,
                (_, Some(c)) if c.is_3den => SessionMode::EdenEditor,
                (true, _) => SessionMode::MainMenu,
                (false, Some(_)) => SessionMode::Disconnected,
            };
            let (tw, _, _) = resources.terrain_world.read().summary();
            let (world_name, mission_name) = match ctx {
                Some(c) => (
                    if c.world_name.is_empty() {
                        tw
                    } else {
                        c.world_name
                    },
                    c.mission_name,
                ),
                None => (tw, String::new()),
            };
            to_json_val(SessionStatusResponse {
                mode,
                world_name,
                mission_name,
                callback_registered: resources.callbacks.is_registered(),
                overlay_play_safeguard_active: resources.bridge_rpc.overlay_safeguard_active(),
            })
        }
        "control" => {
            let req: SessionControlRequest = parse_params("session.control", params)?;
            let action_name = match req.action {
                SessionControlAction::SaveMission => "save_mission",
                SessionControlAction::StartPreview => "start_preview",
            };
            let _ = resources.bridge_rpc.call_sqf(
                "session_control",
                json!({ "action": action_name }),
                Duration::from_secs(10),
            )?;
            to_json_val(SessionControlResponse {
                dispatched: true,
                message: format!("dispatched '{action_name}' to 3DEN"),
            })
        }
        other => Err(ProtocolError::new(
            ErrorCode::UnknownAction,
            format!("unknown session action '{other}'"),
        )),
    }
}
