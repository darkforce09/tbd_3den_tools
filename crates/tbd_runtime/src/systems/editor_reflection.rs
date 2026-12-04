//! System handling the 3DEN menu bar and asset browser actions of `editor.*`:
//! `list_menu`, `invoke_menu`, `get_asset_browser`, and `set_asset_mode`.

use crate::resources::WorldResources;
use crate::systems::screen_support::{args, decode};
use crate::systems::{parse_params, to_json_val};
use serde_json::{Value, json};
use std::time::Duration;
use tbd_protocol::messages::editor::{
    EditorAssetBrowserRequest, EditorAssetBrowserResponse, EditorInvokeMenuRequest,
    EditorInvokeMenuResponse, EditorListMenuRequest, EditorMenuResponse, EditorSetAssetModeRequest,
    EditorSetAssetModeResponse,
};
use tbd_protocol::{ErrorCode, ProtocolError};

/// Dispatches the menu bar and asset browser actions of `editor.*`.
pub fn dispatch(
    resources: &WorldResources,
    action: &str,
    params: Value,
) -> Result<Value, ProtocolError> {
    match action {
        "list_menu" => {
            let _: EditorListMenuRequest = parse_params("editor.list_menu", params)?;
            let resp: EditorMenuResponse = decode(
                "editor_list_menu",
                resources.bridge_rpc.call_sqf(
                    "editor_list_menu",
                    args(json!({})),
                    Duration::from_secs(10),
                )?,
            )?;
            to_json_val(resp)
        }
        "invoke_menu" => {
            let req: EditorInvokeMenuRequest = parse_params("editor.invoke_menu", params)?;
            let targets = [
                req.class_name.is_some(),
                req.path.is_some(),
                req.toolbar_idc.is_some(),
            ];
            if targets.iter().filter(|t| **t).count() != 1 {
                return Err(ProtocolError::new(
                    ErrorCode::InvalidArguments,
                    "editor.invoke_menu needs exactly one of class_name, path, or toolbar_idc",
                ));
            }
            let resp: EditorInvokeMenuResponse = decode(
                "editor_invoke_menu",
                resources.bridge_rpc.call_sqf(
                    "editor_invoke_menu",
                    args(to_json_val(&req)?),
                    Duration::from_secs(10),
                )?,
            )?;
            to_json_val(resp)
        }
        "get_asset_browser" => {
            let mut req: EditorAssetBrowserRequest =
                parse_params("editor.get_asset_browser", params)?;
            req.depth = req.depth.clamp(1, 8);
            req.max_entries = req.max_entries.clamp(1, 5000);
            let resp: EditorAssetBrowserResponse = decode(
                "editor_asset_browser",
                resources.bridge_rpc.call_sqf(
                    "editor_asset_browser",
                    args(to_json_val(&req)?),
                    Duration::from_secs(20),
                )?,
            )?;
            to_json_val(resp)
        }
        "set_asset_mode" => {
            let req: EditorSetAssetModeRequest = parse_params("editor.set_asset_mode", params)?;
            let resp: EditorSetAssetModeResponse = decode(
                "editor_set_asset_mode",
                resources.bridge_rpc.call_sqf(
                    "editor_set_asset_mode",
                    args(to_json_val(&req)?),
                    Duration::from_secs(10),
                )?,
            )?;
            to_json_val(resp)
        }
        other => Err(ProtocolError::new(
            ErrorCode::UnknownAction,
            format!("unknown editor action '{other}'"),
        )),
    }
}
