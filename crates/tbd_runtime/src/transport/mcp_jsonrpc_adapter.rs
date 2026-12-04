//! Model Context Protocol (MCP) JSON-RPC 2.0 handler supporting Streamable HTTP (`/mcp`)
//! and shared tool/resource dispatch against [`WorldResources`].

use crate::dispatch::runtime_router::dispatch_direct;
use crate::resources::WorldResources;
use serde_json::{Value, json};
use std::sync::Arc;
use tbd_protocol::{build_mcp_tools_json, resolve_tool_or_method};

/// Processes an inbound MCP JSON-RPC 2.0 payload (single object or batch array).
///
/// Returns `Ok(None)` for pure JSON-RPC notifications (HTTP `202 Accepted`),
/// or `Ok(Some(response_json))` for requests.
pub fn handle_mcp_jsonrpc(
    resources: &Arc<WorldResources>,
    raw_body: &[u8],
) -> Result<Option<Value>, String> {
    let parsed: Value =
        serde_json::from_slice(raw_body).map_err(|e| format!("invalid JSON-RPC payload: {e}"))?;

    match parsed {
        Value::Array(batch) => {
            if batch.is_empty() {
                return Err("empty JSON-RPC batch".to_string());
            }
            let mut responses = Vec::new();
            for item in batch {
                if let Some(resp) = handle_single_message(resources, item) {
                    responses.push(resp);
                }
            }
            if responses.is_empty() {
                Ok(None)
            } else {
                Ok(Some(Value::Array(responses)))
            }
        }
        single => Ok(handle_single_message(resources, single)),
    }
}

fn handle_single_message(resources: &Arc<WorldResources>, msg: Value) -> Option<Value> {
    let Some(obj) = msg.as_object() else {
        return Some(jsonrpc_error(Value::Null, -32600, "Invalid Request"));
    };

    let req_id = obj.get("id").cloned();
    let Some(method) = obj.get("method").and_then(Value::as_str) else {
        return req_id.map(|id| jsonrpc_error(id, -32600, "Missing 'method' string"));
    };

    let id = req_id?;
    let params = obj.get("params").cloned().unwrap_or_else(|| json!({}));

    match method {
        "initialize" => {
            let requested = params
                .get("protocolVersion")
                .and_then(Value::as_str)
                .unwrap_or("2024-11-05");
            let negotiated = match requested {
                "2025-03-26" | "2024-11-05" => requested,
                _ => "2024-11-05",
            };
            Some(jsonrpc_ok(
                id,
                json!({
                    "protocolVersion": negotiated,
                    "capabilities": {
                        "tools": { "listChanged": true },
                        "resources": { "subscribe": false, "listChanged": false }
                    },
                    "serverInfo": {
                        "name": "tbd-3den-tools",
                        "version": resources.extension_version
                    }
                }),
            ))
        }
        "ping" => Some(jsonrpc_ok(id, json!({}))),
        "tools/list" => Some(jsonrpc_ok(
            id,
            json!({ "tools": build_mcp_tools_json(&resources.external_tools.full_catalog()) }),
        )),
        "tools/call" => {
            let Some(tool_name) = params.get("name").and_then(Value::as_str) else {
                return Some(jsonrpc_error(id, -32602, "tools/call requires params.name"));
            };
            let args = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            let canonical_method = resolve_tool_or_method(tool_name);
            match dispatch_direct(resources, &canonical_method, args) {
                Ok(data) => {
                    let text = serde_json::to_string_pretty(&data).unwrap_or_else(|_| "{}".into());
                    Some(jsonrpc_ok(
                        id,
                        json!({
                            "content": [{ "type": "text", "text": text }],
                            "structuredContent": data,
                            "isError": false
                        }),
                    ))
                }
                Err(err) => {
                    let payload = json!({
                        "code": err.code,
                        "message": err.message,
                    });
                    let text = serde_json::to_string_pretty(&payload).unwrap_or(err.message);
                    Some(jsonrpc_ok(
                        id,
                        json!({
                            "content": [{ "type": "text", "text": text }],
                            "isError": true
                        }),
                    ))
                }
            }
        }
        "resources/list" => Some(jsonrpc_ok(
            id,
            json!({
                "resources": [
                    {
                        "uri": "tbd://status",
                        "name": "Bridge & World Status",
                        "description": "Live Arma 3 3DEN AI Bridge status, world metadata, and cached terrain tile count.",
                        "mimeType": "application/json"
                    },
                    {
                        "uri": "tbd://context/live",
                        "name": "Live 3DEN Editor Context",
                        "description": "Current 3D camera, 2D map center, selected entities, focus zone, and interactive LOS/viewshed probes.",
                        "mimeType": "application/json"
                    }
                ]
            }),
        )),
        "resources/read" => {
            let uri = params.get("uri").and_then(Value::as_str).unwrap_or("");
            let rpc_method = match uri {
                "tbd://status" => "ai_bridge.status",
                "tbd://context/live" => "editor.get_context",
                _ => {
                    return Some(jsonrpc_error(
                        id,
                        -32602,
                        &format!("Unknown resource URI '{uri}'"),
                    ));
                }
            };
            match dispatch_direct(resources, rpc_method, json!({})) {
                Ok(val) => {
                    let text = serde_json::to_string_pretty(&val).unwrap_or_default();
                    Some(jsonrpc_ok(
                        id,
                        json!({
                            "contents": [{
                                "uri": uri,
                                "mimeType": "application/json",
                                "text": text
                            }]
                        }),
                    ))
                }
                Err(err) => Some(jsonrpc_error(id, -32000, &err.message)),
            }
        }
        other => Some(jsonrpc_error(
            id,
            -32601,
            &format!("Method not found: {other}"),
        )),
    }
}

fn jsonrpc_ok(id: Value, result: Value) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": result,
    })
}

fn jsonrpc_error(id: Value, code: i32, message: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {
            "code": code,
            "message": message,
        }
    })
}
