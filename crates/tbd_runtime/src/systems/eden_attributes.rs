//! System handling `attributes.*`: `Cfg3DEN` mission and entity attribute listing,
//! reading, validated writing, and the live attributes dialog fallback.

use crate::resources::WorldResources;
use crate::systems::screen_support::{args, decode, wait_for_displays};
use crate::systems::value_validation::{ValueRule, validate_value};
use crate::systems::{parse_params, to_json_val};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::time::Duration;
use tbd_protocol::messages::attributes::{
    AttributeEntry, AttributeSetResult, AttributesDialogAction, AttributesDialogRequest,
    AttributesDialogResponse, AttributesGetRequest, AttributesGetResponse, AttributesListRequest,
    AttributesListResponse, AttributesSetRequest, AttributesSetResponse,
};
use tbd_protocol::{ErrorCode, ProtocolError};

const IDD_EDIT_ATTRIBUTES: i32 = 315;
const DIALOG_CLOSE_WAIT_MS: u64 = 3000;

/// Dispatches `attributes.*` requests.
pub fn dispatch(
    resources: &WorldResources,
    action: &str,
    params: Value,
) -> Result<Value, ProtocolError> {
    match action {
        "list" => {
            let req: AttributesListRequest = parse_params("attributes.list", params)?;
            let resp: AttributesListResponse = decode(
                "attributes_list",
                resources.bridge_rpc.call_sqf(
                    "attributes_list",
                    args(to_json_val(&req)?),
                    Duration::from_secs(20),
                )?,
            )?;
            to_json_val(resp)
        }
        "get" => {
            let req: AttributesGetRequest = parse_params("attributes.get", params)?;
            let resp: AttributesGetResponse = decode(
                "attributes_get",
                resources.bridge_rpc.call_sqf(
                    "attributes_get",
                    args(to_json_val(&req)?),
                    Duration::from_secs(10),
                )?,
            )?;
            to_json_val(resp)
        }
        "set" => {
            let req: AttributesSetRequest = parse_params("attributes.set", params)?;
            to_json_val(execute_set(resources, req)?)
        }
        "dialog" => {
            let req: AttributesDialogRequest = parse_params("attributes.dialog", params)?;
            let mut resp: AttributesDialogResponse = decode(
                "attributes_dialog",
                resources.bridge_rpc.call_sqf(
                    "attributes_dialog",
                    args(to_json_val(&req)?),
                    Duration::from_secs(10),
                )?,
            )?;
            if matches!(
                req.action,
                AttributesDialogAction::Confirm | AttributesDialogAction::Cancel
            ) {
                // The dialog closes on the frame after its button is pressed.
                resp.ok = wait_for_displays(resources, DIALOG_CLOSE_WAIT_MS, |idds| {
                    !idds.contains(&IDD_EDIT_ATTRIBUTES)
                })
                .is_some();
                if !resp.ok {
                    resp.message = format!("{}, but the dialog is still open", resp.message);
                }
            }
            to_json_val(resp)
        }
        other => Err(ProtocolError::new(
            ErrorCode::UnknownAction,
            format!("unknown attributes action '{other}'"),
        )),
    }
}

/// Validates every change against the attribute definitions of the scope, then writes
/// all valid changes in one SQF call (one undo step). Invalid changes are reported and
/// nothing is written when any change is invalid.
fn execute_set(
    resources: &WorldResources,
    req: AttributesSetRequest,
) -> Result<AttributesSetResponse, ProtocolError> {
    let listing: AttributesListResponse = decode(
        "attributes_list",
        resources.bridge_rpc.call_sqf(
            "attributes_list",
            args(json!({ "scope": req.scope, "entity_id": req.entity_ids.first() })),
            Duration::from_secs(20),
        )?,
    )?;
    let defs: HashMap<String, &AttributeEntry> = listing
        .categories
        .iter()
        .flat_map(|c| c.attributes.iter())
        .map(|a| (a.property.to_ascii_lowercase(), a))
        .collect();

    let mut rejected = Vec::new();
    let mut accepted = Vec::new();
    for change in &req.values {
        // 3DEN property keys are case-insensitive; writes use the listed spelling.
        let def = defs.get(&change.property.to_ascii_lowercase());
        let checked = match def {
            None => Err(format!(
                "unknown property '{}' in scope '{}'",
                change.property, req.scope
            )),
            Some(def) => validate_value(
                &ValueRule::for_attribute(def.kind, &def.options, def.min, def.max),
                &change.value,
            ),
        };
        match checked {
            Ok(value) => accepted.push(json!({
                "property": def.map_or(change.property.as_str(), |d| d.property.as_str()),
                "value": value,
            })),
            Err(message) => rejected.push(AttributeSetResult {
                entity_id: None,
                property: change.property.clone(),
                ok: false,
                before: Value::Null,
                after: Value::Null,
                message,
            }),
        }
    }
    if !rejected.is_empty() {
        return Ok(AttributesSetResponse {
            ok: false,
            results: rejected,
        });
    }

    decode(
        "attributes_set",
        resources.bridge_rpc.call_sqf(
            "attributes_set",
            args(json!({
                "scope": req.scope,
                "entity_ids": req.entity_ids,
                "values": accepted,
                "history_title": req.history_title,
            })),
            Duration::from_secs(20),
        )?,
    )
}
