//! `stdio` MCP JSON-RPC 2.0 loop serving `initialize`, `ping`, `tools/list`, `resources/*`,
//! and forwarding `tools/call` to the live loopback bridge.

use crate::client::{discover_loopback_instances, fetch_tool_catalog, loopback_rpc};
use crate::stdio::stdio_framing::{read_next_stdio_frame, write_stdio_frame};
use crate::stdio::tools_changed_watcher::{SharedOutput, spawn_tools_changed_watcher};
use serde_json::{Value, json};
use std::io::{self, BufRead, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tbd_protocol::messages::ai_bridge::DEFAULT_INSTANCE_PORT_SPAN;
use tbd_protocol::messages::session_control::ListInstancesRequest;
use tbd_protocol::{build_mcp_tools_json, resolve_tool_or_method};

/// Runs the blocking `stdio` MCP JSON-RPC loop until stdin closes. With `watch_tools` set, a
/// background thread pushes `notifications/tools/list_changed` through the same `output`.
pub(crate) fn run_stdio_mcp_loop<R: BufRead, W: Write + Send + 'static>(
    reader: &mut R,
    output: &Arc<Mutex<SharedOutput<W>>>,
    port: u16,
    watch_tools: bool,
) -> io::Result<()> {
    let stop = Arc::new(AtomicBool::new(false));
    if watch_tools {
        spawn_tools_changed_watcher(port, Arc::clone(output), Arc::clone(&stop));
    }
    let result = serve_frames(reader, output, port);
    stop.store(true, Ordering::Relaxed);
    result
}

fn serve_frames<R: BufRead, W: Write>(
    reader: &mut R,
    output: &Mutex<SharedOutput<W>>,
    port: u16,
) -> io::Result<()> {
    while let Some((frame_mode, raw_json)) = read_next_stdio_frame(reader)? {
        output
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .framing
            .get_or_insert(frame_mode);
        if let Some(resp_val) = process_mcp_message(&raw_json, port) {
            let serialized = serde_json::to_string(&resp_val).unwrap_or_default();
            let mut out = output.lock().unwrap_or_else(|e| e.into_inner());
            write_stdio_frame(&mut out.writer, frame_mode, &serialized)?;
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
                        "tools": { "listChanged": true },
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
            "result": { "tools": build_mcp_tools_with_target_port(port) }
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
            let mut args = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            let canonical = resolve_tool_or_method(name);
            if canonical == "session.list_instances" {
                let req: ListInstancesRequest =
                    serde_json::from_value(args).unwrap_or(ListInstancesRequest {
                        start_port: port,
                        count: DEFAULT_INSTANCE_PORT_SPAN,
                    });
                let resp = discover_loopback_instances(req.start_port, req.count);
                let data = serde_json::to_value(&resp).unwrap_or(Value::Null);
                let text = serde_json::to_string_pretty(&data).unwrap_or_default();
                return Some(json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "content": [{ "type": "text", "text": text }],
                        "structuredContent": data,
                        "isError": false
                    }
                }));
            }

            let dest_port = extract_target_port(&mut args).unwrap_or(port);
            let timeout_ms = if canonical == "ai_bridge.wait_events"
                || canonical == "agents.poll_events"
                || canonical == "agents.wait_events"
            {
                35_000
            } else {
                25_000
            };

            match loopback_rpc(dest_port, &canonical, args, timeout_ms) {
                Ok(env) if env.ok => {
                    let data = env.data.unwrap_or(Value::Null);
                    let mut content = Vec::new();
                    if canonical == "vision.screenshot"
                        && let Some(b64) = data.get("image_base64").and_then(Value::as_str)
                    {
                        content.push(json!({
                            "type": "image",
                            "data": b64,
                            "mimeType": "image/png"
                        }));
                    }
                    let text = serde_json::to_string_pretty(&data).unwrap_or_default();
                    content.push(json!({ "type": "text", "text": text }));
                    Some(json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "content": content,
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
                        "port": dest_port,
                        "message": format!(
                            "Could not reach Arma 3 (@tbd_3den_tools) on 127.0.0.1:{dest_port} ({conn_err}). Launch Arma 3 with @CBA_A3 + @tbd_3den_tools or call session_list_instances to discover active ports."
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

fn build_mcp_tools_with_target_port(port: u16) -> Value {
    let mut tools = build_mcp_tools_json(&fetch_tool_catalog(port));
    if let Some(arr) = tools.as_array_mut() {
        for tool in arr {
            let is_discovery =
                tool.get("name").and_then(Value::as_str) == Some("session_list_instances");
            if is_discovery {
                continue;
            }
            if let Some(props) = tool
                .get_mut("inputSchema")
                .and_then(|s| s.get_mut("properties"))
                .and_then(Value::as_object_mut)
            {
                props.entry("target_port".to_string()).or_insert_with(|| {
                    json!({
                        "type": "integer",
                        "minimum": 1024,
                        "maximum": 65535,
                        "description": "Optional loopback bridge port of a specific Arma 3 instance (from session_list_instances)."
                    })
                });
            }
        }
    }
    tools
}

fn extract_target_port(args: &mut Value) -> Option<u16> {
    let obj = args.as_object_mut()?;
    let raw = obj.remove("target_port")?;
    let port_u64 = raw.as_u64()?;
    u16::try_from(port_u64).ok().filter(|&p| p >= 1024)
}
