//! Interactive ACP permission (`session/request_permission`) and elicitation
//! (`session/create_elicitation`) request/response mappers.

use crate::state::ElicitationResponsePayload;
use agent_client_protocol::v1::schema as acp;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use tbd_protocol::messages::agent_sessions::{PermissionOptionDto, PermissionPromptDto};

/// Maps an incoming ACP `RequestPermissionRequest` to [`PermissionPromptDto`].
pub fn map_permission_request(
    live_session_id: u32,
    request: &acp::RequestPermissionRequest,
) -> PermissionPromptDto {
    let title = request
        .meta
        .as_ref()
        .and_then(|m| m.get("title"))
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| request.tool_call.fields.title.clone())
        .unwrap_or_else(|| "Agent tool permission".to_string());

    let options = request
        .options
        .iter()
        .filter_map(|opt| {
            let kind = match opt.kind {
                acp::PermissionOptionKind::AllowOnce => "allow_once",
                acp::PermissionOptionKind::AllowAlways => "allow_always",
                acp::PermissionOptionKind::RejectOnce => "reject_once",
                acp::PermissionOptionKind::RejectAlways => "reject_always",
                _ => return None,
            };
            Some(PermissionOptionDto {
                option_id: opt.option_id.0.to_string(),
                label: opt.name.clone(),
                kind: kind.to_string(),
            })
        })
        .collect();

    PermissionPromptDto {
        live_session_id,
        title,
        options,
    }
}

/// Converts a user's chosen `option_id` (or `None` to cancel) into an ACP permission response.
pub fn map_permission_response(option_id: Option<String>) -> acp::RequestPermissionResponse {
    let outcome = match option_id {
        Some(opt) => acp::RequestPermissionOutcome::Selected(acp::SelectedPermissionOutcome::new(
            acp::PermissionOptionId::new(opt),
        )),
        None => acp::RequestPermissionOutcome::Cancelled,
    };
    acp::RequestPermissionResponse::new(outcome)
}

/// Extracts the optional ACP session ID and event JSON payload from an elicitation request.
pub fn map_elicitation_request(request: &acp::CreateElicitationRequest) -> (Option<String>, Value) {
    match &request.mode {
        acp::ElicitationMode::Form(form) => {
            let sid = scope_session_id(&form.scope);
            let fields: Vec<String> = form.requested_schema.properties.keys().cloned().collect();
            (
                sid,
                json!({
                    "mode": "form",
                    "message": request.message,
                    "fields": fields,
                }),
            )
        }
        acp::ElicitationMode::Url(url_mode) => {
            let sid = scope_session_id(&url_mode.scope);
            (
                sid,
                json!({
                    "mode": "url",
                    "message": request.message,
                    "url": url_mode.url,
                    "elicitation_id": url_mode.elicitation_id.0.as_ref(),
                }),
            )
        }
        _ => (
            None,
            json!({
                "mode": "unknown",
                "message": request.message,
            }),
        ),
    }
}

/// Converts a user's [`ElicitationResponsePayload`] into an ACP `CreateElicitationResponse`.
pub fn map_elicitation_response(
    response: ElicitationResponsePayload,
) -> acp::CreateElicitationResponse {
    let action = match response {
        ElicitationResponsePayload::Accept(content) => {
            let mut map = BTreeMap::new();
            if let Value::Object(obj) = content {
                for (k, v) in obj {
                    let wire = match v {
                        Value::String(s) => acp::ElicitationContentValue::String(s),
                        Value::Bool(b) => acp::ElicitationContentValue::Boolean(b),
                        Value::Number(n) => {
                            if let Some(i) = n.as_i64() {
                                acp::ElicitationContentValue::Integer(i)
                            } else if let Some(f) = n.as_f64() {
                                acp::ElicitationContentValue::Number(f)
                            } else {
                                acp::ElicitationContentValue::String(n.to_string())
                            }
                        }
                        Value::Array(arr) => acp::ElicitationContentValue::StringArray(
                            arr.into_iter()
                                .filter_map(|x| x.as_str().map(str::to_string))
                                .collect(),
                        ),
                        other => acp::ElicitationContentValue::String(other.to_string()),
                    };
                    map.insert(k, wire);
                }
            }
            acp::ElicitationAction::Accept(acp::ElicitationAcceptAction::new().content(map))
        }
        ElicitationResponsePayload::Decline => acp::ElicitationAction::Decline,
        ElicitationResponsePayload::Cancel => acp::ElicitationAction::Cancel,
    };
    acp::CreateElicitationResponse::new(action)
}

fn scope_session_id(scope: &acp::ElicitationScope) -> Option<String> {
    match scope {
        acp::ElicitationScope::Session(s) => Some(s.session_id.0.to_string()),
        _ => None,
    }
}
