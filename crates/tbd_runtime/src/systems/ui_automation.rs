//! System handling `ui.list_displays`, `ui.inspect_display`, and `ui.interact`.

use crate::resources::WorldResources;
use crate::systems::{parse_params, to_json_val};
use serde_json::{Value, json};
use std::time::Duration;
use tbd_protocol::messages::ui::{
    InspectDisplayRequest, InspectDisplayResponse, ListDisplaysRequest, ListDisplaysResponse,
    UiInteractAction, UiInteractRequest, UiInteractResponse,
};
use tbd_protocol::{ErrorCode, ProtocolError};

/// Dispatches `ui.*` requests to the live Arma 3 UI thread.
pub fn dispatch(
    resources: &WorldResources,
    action: &str,
    params: Value,
) -> Result<Value, ProtocolError> {
    match action {
        "list_displays" => {
            let _: ListDisplaysRequest = parse_params("ui.list_displays", params)?;
            let raw = resources.bridge_rpc.call_sqf(
                "list_displays",
                json!({}),
                Duration::from_secs(10),
            )?;
            let resp: ListDisplaysResponse = serde_json::from_value(raw).map_err(|e| {
                ProtocolError::new(
                    ErrorCode::InternalError,
                    format!("invalid list_displays response from SQF: {e}"),
                )
            })?;
            to_json_val(resp)
        }
        "inspect_display" => {
            let req: InspectDisplayRequest = parse_params("ui.inspect_display", params)?;
            let raw = resources.bridge_rpc.call_sqf(
                "inspect_display",
                json!({
                    "idd": req.idd,
                    "only_shown": req.only_shown,
                    "include_list_items": req.include_list_items,
                }),
                Duration::from_secs(10),
            )?;
            let resp: InspectDisplayResponse = serde_json::from_value(raw).map_err(|e| {
                ProtocolError::new(
                    ErrorCode::InternalError,
                    format!("invalid inspect_display response from SQF: {e}"),
                )
            })?;
            to_json_val(resp)
        }
        "interact" => {
            let req: UiInteractRequest = parse_params("ui.interact", params)?;
            if req.action == UiInteractAction::SendKey {
                return handle_send_key(resources, &req);
            }
            if req.action == UiInteractAction::DoubleClick {
                return handle_double_click(resources, &req);
            }
            let action_str = match req.action {
                UiInteractAction::Activate => "activate",
                UiInteractAction::SetText => "set_text",
                UiInteractAction::LbSetCurSel => "lb_set_cur_sel",
                UiInteractAction::TvSetCurSel => "tv_set_cur_sel",
                UiInteractAction::CbSetChecked => "cb_set_checked",
                UiInteractAction::SetFocus => "set_focus",
                UiInteractAction::CloseDisplay => "close_display",
                UiInteractAction::SendKey | UiInteractAction::DoubleClick => unreachable!(),
            };
            let raw = resources.bridge_rpc.call_sqf(
                "ui_interact",
                json!({
                    "idd": req.idd,
                    "idc": req.idc,
                    "action": action_str,
                    "text": req.text,
                    "index": req.index,
                    "tree_path": req.tree_path,
                    "exit_code": req.exit_code,
                }),
                Duration::from_secs(10),
            )?;
            let resp: UiInteractResponse = serde_json::from_value(raw).map_err(|e| {
                ProtocolError::new(
                    ErrorCode::InternalError,
                    format!("invalid ui_interact response from SQF: {e}"),
                )
            })?;
            to_json_val(resp)
        }
        other => Err(ProtocolError::new(
            ErrorCode::UnknownAction,
            format!("unknown ui action '{other}'"),
        )),
    }
}

fn handle_send_key(
    resources: &WorldResources,
    req: &UiInteractRequest,
) -> Result<Value, ProtocolError> {
    let key_str = req.key.as_deref().unwrap_or("enter");
    let vk = parse_virtual_key(key_str).ok_or_else(|| {
        ProtocolError::new(
            ErrorCode::InvalidArguments,
            format!("unsupported key '{key_str}' (use enter, escape, space, tab, up, down, left, right, or numeric VK code)"),
        )
    })?;
    if let Some(idc) = req.idc {
        let _ = resources.bridge_rpc.call_sqf(
            "ui_interact",
            json!({ "idd": req.idd, "idc": idc, "action": "set_focus" }),
            Duration::from_secs(5),
        );
    }
    match resources.window_input.send_key(vk) {
        Ok(()) => to_json_val(UiInteractResponse {
            ok: true,
            message: format!("Sent key '{key_str}' (VK 0x{vk:02X}) to Arma 3 window"),
        }),
        Err(err) => to_json_val(UiInteractResponse {
            ok: false,
            message: err,
        }),
    }
}

fn handle_double_click(
    resources: &WorldResources,
    req: &UiInteractRequest,
) -> Result<Value, ProtocolError> {
    let raw = resources.bridge_rpc.call_sqf(
        "ui_interact",
        json!({
            "idd": req.idd,
            "idc": req.idc,
            "action": "compute_click_point",
            "index": req.index,
        }),
        Duration::from_secs(10),
    )?;
    if raw.get("ok").and_then(Value::as_bool) != Some(true) {
        let msg = raw
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("failed to compute click point")
            .to_string();
        return to_json_val(UiInteractResponse {
            ok: false,
            message: msg,
        });
    }
    let x_frac = raw.get("x_frac").and_then(Value::as_f64).unwrap_or(0.5);
    let y_frac = raw.get("y_frac").and_then(Value::as_f64).unwrap_or(0.5);
    match resources
        .window_input
        .click_client_fraction(x_frac, y_frac, true)
    {
        Ok(()) => to_json_val(UiInteractResponse {
            ok: true,
            message: format!(
                "Double-clicked control {:?} on display #{} at ({x_frac:.3}, {y_frac:.3})",
                req.idc, req.idd
            ),
        }),
        Err(err) => to_json_val(UiInteractResponse {
            ok: false,
            message: err,
        }),
    }
}

fn parse_virtual_key(raw: &str) -> Option<u16> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "enter" | "return" => Some(0x0D),
        "escape" | "esc" => Some(0x1B),
        "space" => Some(0x20),
        "tab" => Some(0x09),
        "up" => Some(0x26),
        "down" => Some(0x28),
        "left" => Some(0x25),
        "right" => Some(0x27),
        other => other.parse::<u16>().ok(),
    }
}
