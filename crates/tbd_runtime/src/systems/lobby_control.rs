//! System handling `lobby.get_state`, `lobby.select_slot`, and `lobby.continue`.

use crate::resources::WorldResources;
use crate::systems::{parse_params, to_json_val};
use serde_json::{Value, json};
use std::time::{Duration, Instant};
use tbd_protocol::messages::lobby::{
    LobbyContinueRequest, LobbyContinueResponse, LobbyGetStateRequest, LobbySelectSlotRequest,
    LobbySelectSlotResponse, LobbySlotRef, LobbyStateResponse,
};
use tbd_protocol::{ErrorCode, ProtocolError};

const VK_RETURN: u16 = 0x0D;
const VK_SPACE: u16 = 0x20;

/// Dispatches `lobby.*` deterministic MP lobby inspection, slotting, and continue requests.
pub fn dispatch(
    resources: &WorldResources,
    action: &str,
    params: Value,
) -> Result<Value, ProtocolError> {
    match action {
        "get_state" => {
            let _: LobbyGetStateRequest = parse_params("lobby.get_state", params)?;
            let state = fetch_lobby_state(resources)?;
            to_json_val(state)
        }
        "select_slot" => {
            let req: LobbySelectSlotRequest = parse_params("lobby.select_slot", params)?;
            let resp = execute_select_slot(resources, &req)?;
            to_json_val(resp)
        }
        "continue" => {
            let req: LobbyContinueRequest = parse_params("lobby.continue", params)?;
            let resp = execute_continue(resources, &req)?;
            to_json_val(resp)
        }
        other => Err(ProtocolError::new(
            ErrorCode::UnknownAction,
            format!("unknown lobby action '{other}'"),
        )),
    }
}

fn fetch_lobby_state(resources: &WorldResources) -> Result<LobbyStateResponse, ProtocolError> {
    let raw =
        resources
            .bridge_rpc
            .call_sqf("lobby_get_state", json!({}), Duration::from_secs(10))?;
    serde_json::from_value(raw).map_err(|e| {
        ProtocolError::new(
            ErrorCode::InternalError,
            format!("invalid lobby_get_state response from SQF: {e}"),
        )
    })
}

fn execute_select_slot(
    resources: &WorldResources,
    req: &LobbySelectSlotRequest,
) -> Result<LobbySelectSlotResponse, ProtocolError> {
    let prep = resources.bridge_rpc.call_sqf(
        "lobby_prepare_slot",
        json!({
            "side": req.side,
            "squad": req.squad,
            "squad_index": req.squad_index,
            "role": req.role,
            "role_index": req.role_index,
            "row_index": req.row_index,
        }),
        Duration::from_secs(10),
    )?;

    let status = prep
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("error")
        .to_string();
    let msg = prep
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let selected_slot: Option<LobbySlotRef> = prep
        .get("selected_slot")
        .filter(|v| !v.is_null())
        .and_then(|v| serde_json::from_value(v.clone()).ok());

    if status == "already_slotted" {
        let lobby = fetch_lobby_state(resources).ok();
        return Ok(LobbySelectSlotResponse {
            ok: true,
            status,
            message: msg,
            selected_slot,
            lobby,
        });
    }
    if status != "prepared" {
        let lobby = fetch_lobby_state(resources).ok();
        return Ok(LobbySelectSlotResponse {
            ok: false,
            status,
            message: msg,
            selected_slot,
            lobby,
        });
    }

    let Some(slot_ref) = selected_slot else {
        let lobby = fetch_lobby_state(resources).ok();
        return Ok(LobbySelectSlotResponse {
            ok: false,
            status: "not_found".to_string(),
            message: "lobby_prepare_slot returned no target slot metadata".to_string(),
            selected_slot: None,
            lobby,
        });
    };

    let was_slotted = prep
        .get("was_slotted")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let prev_side = prep
        .get("prev_side")
        .and_then(Value::as_str)
        .unwrap_or("unassigned")
        .to_string();

    // Primary deterministic keyboard trigger: Spacebar on the focused & selected listbox row.
    if let Err(err) = resources.window_input.send_key(VK_SPACE) {
        let lobby = fetch_lobby_state(resources).ok();
        return Ok(LobbySelectSlotResponse {
            ok: false,
            status: "input_unavailable".to_string(),
            message: format!("failed to send Spacebar to Arma 3 lobby: {err}"),
            selected_slot: Some(slot_ref),
            lobby,
        });
    }

    let mut settled = wait_for_slotted(resources, &slot_ref.side, was_slotted, &prev_side, 900);

    // Fallback: if Spacebar did not claim the slot, try Enter once (also supported by Arma 3).
    if !is_me_slotted_on(&settled, &slot_ref.side) {
        let _ = resources.window_input.send_key(VK_RETURN);
        settled = wait_for_slotted(resources, &slot_ref.side, was_slotted, &prev_side, 600);
    }

    if is_me_slotted_on(&settled, &slot_ref.side) {
        let _ = resources.bridge_rpc.call_sqf(
            "lobby_confirm_slot",
            json!({ "slot": slot_ref }),
            Duration::from_secs(5),
        );
        let refreshed = fetch_lobby_state(resources).ok().or(settled);
        Ok(LobbySelectSlotResponse {
            ok: true,
            status: "slotted".to_string(),
            message: format!(
                "Slotted into '{}' -> '{}' ({})",
                slot_ref.squad, slot_ref.role, slot_ref.side
            ),
            selected_slot: Some(slot_ref),
            lobby: refreshed,
        })
    } else {
        let refreshed = fetch_lobby_state(resources).ok().or(settled);
        Ok(LobbySelectSlotResponse {
            ok: false,
            status: "slot_occupied_or_unavailable".to_string(),
            message: format!(
                "Could not claim '{}' -> '{}' ({}); slot may already be occupied by another player",
                slot_ref.squad, slot_ref.role, slot_ref.side
            ),
            selected_slot: Some(slot_ref),
            lobby: refreshed,
        })
    }
}

fn wait_for_slotted(
    resources: &WorldResources,
    target_side: &str,
    was_slotted: bool,
    prev_side: &str,
    max_wait_ms: u64,
) -> Option<LobbyStateResponse> {
    let deadline = Instant::now() + Duration::from_millis(max_wait_ms);
    let mut latest = None;
    let same_side_switch = was_slotted && prev_side == target_side;
    if same_side_switch {
        std::thread::sleep(Duration::from_millis(250));
        return fetch_lobby_state(resources).ok();
    }
    while Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(150));
        if let Ok(state) = fetch_lobby_state(resources) {
            let ok = is_me_slotted_on(&Some(state.clone()), target_side);
            latest = Some(state);
            if ok {
                break;
            }
        }
    }
    latest
}

fn is_me_slotted_on(state: &Option<LobbyStateResponse>, target_side: &str) -> bool {
    let Some(st) = state else {
        return false;
    };
    if let Some(me) = st.players.iter().find(|p| p.is_me) {
        me.slotted && me.side.eq_ignore_ascii_case(target_side)
    } else {
        st.can_continue
    }
}

fn execute_continue(
    resources: &WorldResources,
    req: &LobbyContinueRequest,
) -> Result<LobbyContinueResponse, ProtocolError> {
    let raw =
        resources
            .bridge_rpc
            .call_sqf("lobby_continue", json!({}), Duration::from_secs(10))?;
    let ok = raw.get("ok").and_then(Value::as_bool).unwrap_or(false);
    let from_stage = raw
        .get("from_stage")
        .and_then(Value::as_str)
        .unwrap_or("other")
        .to_string();
    let display_idd = raw.get("display_idd").and_then(Value::as_i64).unwrap_or(-1) as i32;
    let message = raw
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    let wait_ms = req.wait_ms.min(15_000);
    if ok && wait_ms > 0 && from_stage != "live_mission" {
        let deadline = Instant::now() + Duration::from_millis(wait_ms);
        while Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(150));
            if let Some(ctx) = resources.bridge_rpc.latest_context() {
                let stage = stage_from_idds(&ctx.active_display_idds, ctx.is_3den);
                if stage != from_stage {
                    return Ok(LobbyContinueResponse {
                        ok: true,
                        from_stage,
                        current_stage: stage,
                        display_idd,
                        active_display_idds: ctx.active_display_idds,
                        message,
                    });
                }
            }
        }
    }

    let (current_stage, active_display_idds) = match resources.bridge_rpc.latest_context() {
        Some(ctx) => (
            stage_from_idds(&ctx.active_display_idds, ctx.is_3den),
            ctx.active_display_idds,
        ),
        None => (from_stage.clone(), Vec::new()),
    };

    Ok(LobbyContinueResponse {
        ok,
        from_stage,
        current_stage,
        display_idd,
        active_display_idds,
        message,
    })
}

fn stage_from_idds(idds: &[i32], is_3den: bool) -> String {
    if idds.contains(&46) {
        "live_mission".to_string()
    } else if idds.contains(&52) || idds.contains(&53) || idds.contains(&37) {
        "briefing".to_string()
    } else if idds.contains(&70) {
        "role_assignment".to_string()
    } else if idds.contains(&132) {
        "host_settings".to_string()
    } else if is_3den {
        "eden_editor".to_string()
    } else {
        "other".to_string()
    }
}
