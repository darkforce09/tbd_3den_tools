//! `stdio` MCP JSON-RPC 2.0 loop serving `initialize`, `ping`, `tools/list`, `resources/*`,
//! and forwarding `tools/call` to the live loopback bridge.

use crate::client::loopback_rpc;
use crate::stdio::stdio_framing::{read_next_stdio_frame, write_stdio_frame};
use serde_json::{Value, json};
use std::io::{self, BufRead, Write};
use tbd_protocol::{build_mcp_tools_json, resolve_tool_or_method};

/// Runs the blocking `stdio` MCP JSON-RPC loop until stdin closes.
pub(crate) fn run_stdio_mcp_loop<R: BufRead, W: Write>(
    reader: &mut R,
    writer: &mut W,
    port: u16,
) -> io::Result<()> {
    while let Some((frame_mode, raw_json)) = read_next_stdio_frame(reader)? {
        if let Some(resp_val) = process_mcp_message(&raw_json, port) {
            let serialized = serde_json::to_string(&resp_val).unwrap_or_default();
            write_stdio_frame(writer, frame_mode, &serialized)?;
        }
    }
    Ok(())
}

fn process_mcp_message(raw_json: &[u8], port: u16) -> Option<Value> {
    let parsed: Value = match serde_json::from_slice(raw_json) {
        Ok(v) => v,
        Err(e) => {
            return Some(json!({
                "jsonrpc": "2.0",
                "id": Value::Null,
                "error": { "code": -32700, "message": format!("Parse error: {e}") }
            }));
        }
    };

    let Some(obj) = parsed.as_object() else {
        return Some(json!({
            "jsonrpc": "2.0",
            "id": Value::Null,
            "error": { "code": -32600, "message": "Invalid Request" }
        }));
    };

    let id = obj.get("id")?.clone();
    let Some(method) = obj.get("method").and_then(Value::as_str) else {
        return Some(json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": { "code": -32600, "message": "Missing method" }
        }));
    };
    let params = obj.get("params").cloned().unwrap_or_else(|| json!({}));

    match method {
        "initialize" => {
            let req_ver = params
                .get("protocolVersion")
                .and_then(Value::as_str)
                .unwrap_or("2024-11-05");
            let negotiated = match req_ver {
                "2025-03-26" | "2024-11-05" => req_ver,
                _ => "2024-11-05",
            };
            Some(json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "protocolVersion": negotiated,
                    "capabilities": {
                        "tools": { "listChanged": false },
                        "resources": { "subscribe": false, "listChanged": false }
                    },
                    "serverInfo": {
                        "name": "tbd-3den-tools",
                        "version": env!("CARGO_PKG_VERSION")
                    }
                }
            }))
        }
        "ping" => Some(json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {}
        })),
        "tools/list" => Some(json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": { "tools": build_mcp_tools_json() }
        })),
        "resources/list" => Some(json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {
                "resources": [
                    {
                        "uri": "tbd://status",
                        "name": "Bridge & World Status",
                        "mimeType": "application/json"
                    },
                    {
                        "uri": "tbd://context/live",
                        "name": "Live 3DEN Editor Context",
                        "mimeType": "application/json"
                    }
                ]
            }
        })),
        "resources/read" => {
            let uri = params.get("uri").and_then(Value::as_str).unwrap_or("");
            let rpc_method = match uri {
                "tbd://status" => "ai_bridge.status",
                "tbd://context/live" => "editor.get_context",
                _ => {
                    return Some(json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "error": { "code": -32602, "message": format!("Unknown resource URI '{uri}'") }
                    }));
                }
            };
            match loopback_rpc(port, rpc_method, json!({}), 10_000) {
                Ok(env) if env.ok => {
                    let text = serde_json::to_string_pretty(&env.data).unwrap_or_default();
                    Some(json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "contents": [{ "uri": uri, "mimeType": "application/json", "text": text }]
                        }
                    }))
                }
                Ok(env) => Some(json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "error": { "code": -32000, "message": serde_json::to_string(&env.error).unwrap_or_default() }
                })),
                Err(err) => Some(json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "error": { "code": -32000, "message": err.to_string() }
                })),
            }
        }
        "tools/call" => {
            let Some(name) = params.get("name").and_then(Value::as_str) else {
                return Some(json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "error": { "code": -32602, "message": "Missing params.name" }
                }));
            };
            let args = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            let canonical = resolve_tool_or_method(name);
            let timeout_ms = if canonical == "ai_bridge.wait_events"
                || canonical == "agents.poll_events"
                || canonical == "agents.wait_events"
            {
                35_000
            } else {
                25_000
            };

            match loopback_rpc(port, &canonical, args, timeout_ms) {
                Ok(env) if env.ok => {
                    let data = env.data.unwrap_or(Value::Null);
                    let text = serde_json::to_string_pretty(&data).unwrap_or_default();
                    Some(json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "content": [{ "type": "text", "text": text }],
                            "structuredContent": data,
                            "isError": false
                        }
                    }))
                }
                Ok(env) => {
                    let text = serde_json::to_string_pretty(&env.error).unwrap_or_default();
                    Some(json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "content": [{ "type": "text", "text": text }],
                            "isError": true
                        }
                    }))
                }
                Err(conn_err) => {
                    let diag = json!({
                        "code": "arma3_bridge_unreachable",
                        "port": port,
                        "message": format!(
                            "Could not reach Arma 3 (@tbd_3den_tools) on 127.0.0.1:{port} ({conn_err}). Launch Arma 3 with @CBA_A3 + @tbd_3den_tools and open Eden Editor."
                        )
                    });
                    let text = serde_json::to_string_pretty(&diag).unwrap_or_default();
                    Some(json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "content": [{ "type": "text", "text": text }],
                            "isError": true
                        }
                    }))
                }
            }
        }
        other => Some(json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": { "code": -32601, "message": format!("Method not found: {other}") }
        })),
    }
}
