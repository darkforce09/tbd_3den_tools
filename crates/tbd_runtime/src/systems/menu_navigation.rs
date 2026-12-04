//! System handling `menu.*`: main menu, server browser, and pause menu inspection and
//! navigation. Buttons are pressed through `ctrlActivate`; multi-dialog flows (join with
//! password, direct connect) are sequenced here and verified against the open displays.

use crate::resources::WorldResources;
use crate::systems::screen_support::{
    args, decode, open_display_idds, wait_for_display_change, wait_for_displays,
};
use crate::systems::{parse_params, to_json_val};
use serde_json::{Value, json};
use std::time::Duration;
use tbd_protocol::messages::menu::{
    MenuActivateRequest, MenuActivateResponse, MenuGetStateRequest, MenuServerBrowserAction,
    MenuServerBrowserRequest, MenuServerBrowserResponse, MenuStateResponse,
};
use tbd_protocol::{ErrorCode, ProtocolError};

const IDD_SERVER_BROWSER: i32 = 8;
const IDD_DIRECT_CONNECT: i32 = 19;
const IDD_PASSWORD: i32 = 64;
const DEFAULT_PORT: u16 = 2302;
const IDC_OK: i32 = 1;

/// Dispatches `menu.*` requests.
pub fn dispatch(
    resources: &WorldResources,
    action: &str,
    params: Value,
) -> Result<Value, ProtocolError> {
    match action {
        "get_state" => {
            let req: MenuGetStateRequest = parse_params("menu.get_state", params)?;
            to_json_val(get_state(resources, req.include_hidden)?)
        }
        "activate" => {
            let req: MenuActivateRequest = parse_params("menu.activate", params)?;
            to_json_val(activate(resources, &req)?)
        }
        "server_browser" => {
            let req: MenuServerBrowserRequest = parse_params("menu.server_browser", params)?;
            to_json_val(server_browser(resources, &req)?)
        }
        other => Err(ProtocolError::new(
            ErrorCode::UnknownAction,
            format!("unknown menu action '{other}'"),
        )),
    }
}

fn get_state(
    resources: &WorldResources,
    include_hidden: bool,
) -> Result<MenuStateResponse, ProtocolError> {
    decode(
        "menu_get_state",
        resources.bridge_rpc.call_sqf(
            "menu_get_state",
            args(json!({ "include_hidden": include_hidden })),
            Duration::from_secs(10),
        )?,
    )
}

/// Presses one control: `ctrlActivate` in SQF, or with `click` a real mouse click at the
/// control centre that SQF reports; returns `(ok, status, message)`.
fn press(
    resources: &WorldResources,
    idd: Option<i32>,
    idc: Option<i32>,
    class_name: Option<&str>,
    click: bool,
) -> Result<(bool, String, String), ProtocolError> {
    let raw = resources.bridge_rpc.call_sqf(
        "menu_activate",
        args(json!({ "idd": idd, "idc": idc, "class_name": class_name, "click": click })),
        Duration::from_secs(10),
    )?;
    let ok = raw.get("ok").and_then(Value::as_bool).unwrap_or(false);
    let status = str_field(&raw, "status", "error");
    let message = str_field(&raw, "message", "");
    if !(ok && click) {
        return Ok((ok, status, message));
    }
    let x = raw.get("x_frac").and_then(Value::as_f64).unwrap_or(0.5);
    let y = raw.get("y_frac").and_then(Value::as_f64).unwrap_or(0.5);
    Ok(
        match resources.window_input.click_client_fraction(x, y, false) {
            Ok(()) => (true, "clicked".to_string(), message),
            Err(err) => (false, "input_unavailable".to_string(), err),
        },
    )
}

fn activate(
    resources: &WorldResources,
    req: &MenuActivateRequest,
) -> Result<MenuActivateResponse, ProtocolError> {
    let before = open_display_idds(resources)?;
    let (ok, status, message) = press(
        resources,
        req.idd,
        req.target.idc,
        req.target.class_name.as_deref(),
        req.click,
    )?;
    if ok && req.wait_ms > 0 {
        wait_for_display_change(resources, &before, req.wait_ms);
    }
    Ok(MenuActivateResponse {
        ok,
        status,
        message,
        state: get_state(resources, false)?,
    })
}

fn server_browser(
    resources: &WorldResources,
    req: &MenuServerBrowserRequest,
) -> Result<MenuServerBrowserResponse, ProtocolError> {
    let idds = open_display_idds(resources)?;
    if idds.last() != Some(&IDD_SERVER_BROWSER) {
        return finish(
            resources,
            false,
            "not_in_server_browser",
            "the server browser is not the top screen (open it with menu.activate class_name \"ServerBrowser\")",
        );
    }
    let wait_ms = req.wait_ms.min(15_000);
    match req.action {
        MenuServerBrowserAction::SetTab => {
            let Some(tab) = req.tab.as_deref() else {
                return Err(missing("tab"));
            };
            let (ok, status, message) =
                press(resources, Some(IDD_SERVER_BROWSER), None, Some(tab), false)?;
            finish(resources, ok, &status, &message)
        }
        MenuServerBrowserAction::SelectRow => {
            let row = req.row_index.ok_or_else(|| missing("row_index"))?;
            let (ok, status, message) = select_row(resources, row)?;
            finish(resources, ok, &status, &message)
        }
        MenuServerBrowserAction::Join => {
            let row = req.row_index.ok_or_else(|| missing("row_index"))?;
            let (ok, status, message) = select_row(resources, row)?;
            if !ok {
                return finish(resources, false, &status, &message);
            }
            let (ok, status, message) = press(
                resources,
                Some(IDD_SERVER_BROWSER),
                None,
                Some("CA_Join"),
                true,
            )?;
            if !ok {
                return finish(resources, false, &status, &message);
            }
            let after = wait_for_display_change(resources, &idds, wait_ms);
            answer_password(resources, &after, req.password.as_deref(), wait_ms)
        }
        MenuServerBrowserAction::DirectConnect => {
            let ip = req.ip.as_deref().ok_or_else(|| missing("ip"))?;
            let (ok, status, message) = press(
                resources,
                Some(IDD_SERVER_BROWSER),
                None,
                Some("CA_BRemote"),
                true,
            )?;
            if !ok {
                return finish(resources, false, &status, &message);
            }
            if wait_for_displays(resources, wait_ms, |d| {
                d.last() == Some(&IDD_DIRECT_CONNECT)
            })
            .is_none()
            {
                return finish(
                    resources,
                    false,
                    "timeout",
                    "Direct Connect dialog did not open",
                );
            }
            let port = req.port.unwrap_or(DEFAULT_PORT).to_string();
            let (ok, status, message) = fill_dialog(
                resources,
                IDD_DIRECT_CONNECT,
                &[("CA_ValueAddress", ip), ("CA_ValuePort", &port)],
                wait_ms,
            )?;
            if !ok {
                return finish(resources, false, &status, &message);
            }
            let after = open_display_idds(resources)?;
            answer_password(resources, &after, req.password.as_deref(), wait_ms)
        }
    }
}

/// Fills the password prompt when one is open; otherwise reports the screen reached.
fn answer_password(
    resources: &WorldResources,
    idds: &[i32],
    password: Option<&str>,
    wait_ms: u64,
) -> Result<MenuServerBrowserResponse, ProtocolError> {
    if idds.last() != Some(&IDD_PASSWORD) {
        return finish(
            resources,
            true,
            "done",
            "connect request sent; `state` shows the screen it reached",
        );
    }
    let Some(password) = password else {
        return finish(
            resources,
            false,
            "password_required",
            "the server asks for a password; repeat with `password`",
        );
    };
    let (ok, status, message) = fill_dialog(
        resources,
        IDD_PASSWORD,
        &[("ValuePassword", password)],
        wait_ms,
    )?;
    if !ok {
        return finish(resources, false, &status, &message);
    }
    finish(
        resources,
        true,
        "done",
        "password sent; `state` shows the screen it reached",
    )
}

fn select_row(
    resources: &WorldResources,
    row: i32,
) -> Result<(bool, String, String), ProtocolError> {
    let raw = resources.bridge_rpc.call_sqf(
        "menu_select_row",
        args(json!({ "idd": IDD_SERVER_BROWSER, "row_index": row })),
        Duration::from_secs(10),
    )?;
    Ok((
        raw.get("ok").and_then(Value::as_bool).unwrap_or(false),
        str_field(&raw, "status", "error"),
        str_field(&raw, "message", ""),
    ))
}

/// Writes edit-box texts by control class on `idd`, presses its OK button (IDC 1) with a
/// real click, and waits for the dialog to close.
fn fill_dialog(
    resources: &WorldResources,
    idd: i32,
    fields: &[(&str, &str)],
    wait_ms: u64,
) -> Result<(bool, String, String), ProtocolError> {
    let fields: Vec<Value> = fields
        .iter()
        .map(|(class_name, text)| json!({ "class_name": class_name, "text": text }))
        .collect();
    let raw = resources.bridge_rpc.call_sqf(
        "menu_fill_dialog",
        args(json!({ "idd": idd, "fields": fields })),
        Duration::from_secs(10),
    )?;
    if !raw.get("ok").and_then(Value::as_bool).unwrap_or(false) {
        return Ok((
            false,
            str_field(&raw, "status", "error"),
            str_field(&raw, "message", ""),
        ));
    }
    let (ok, status, message) = press(resources, Some(idd), Some(IDC_OK), None, true)?;
    if !ok {
        return Ok((ok, status, message));
    }
    if wait_for_displays(resources, wait_ms, |d| d.last() != Some(&idd)).is_none() {
        return Ok((
            false,
            "not_confirmed".to_string(),
            format!("display #{idd} is still open after pressing OK"),
        ));
    }
    Ok((
        true,
        "confirmed".to_string(),
        format!("display #{idd} confirmed"),
    ))
}

fn finish(
    resources: &WorldResources,
    ok: bool,
    status: &str,
    message: &str,
) -> Result<MenuServerBrowserResponse, ProtocolError> {
    Ok(MenuServerBrowserResponse {
        ok,
        status: status.to_string(),
        message: message.to_string(),
        state: get_state(resources, false)?,
    })
}

fn missing(field: &str) -> ProtocolError {
    ProtocolError::new(
        ErrorCode::InvalidArguments,
        format!("menu.server_browser needs `{field}` for this action"),
    )
}

fn str_field(raw: &Value, key: &str, default: &str) -> String {
    raw.get(key)
        .and_then(Value::as_str)
        .unwrap_or(default)
        .to_string()
}
