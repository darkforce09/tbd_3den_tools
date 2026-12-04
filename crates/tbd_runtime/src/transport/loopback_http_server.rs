//! Loopback-only (`127.0.0.1`) HTTP/1.1 server hosting MCP Streamable HTTP (`/mcp`),
//! OpenAPI 3.1 (`/openapi.json`), OpenAI tools (`/tools/openai.json`), JSON-RPC (`/rpc`),
//! status (`/status`), `"Ask AI"` long-polling (`/events/wait`), and live agent event
//! long-polling (`/agents/events/wait`).

use crate::dispatch::runtime_router::dispatch_direct;
use crate::resources::WorldResources;
use crate::resources::env_config::bridge_port_override;
use crate::transport::http_wire_codec::{
    read_http_request, write_http_empty, write_http_json, write_http_sse_message,
    write_http_sse_stream_headers, write_sse_event, write_sse_keepalive,
};
use crate::transport::mcp_jsonrpc_adapter::handle_mcp_jsonrpc;
use parking_lot::Mutex;
use serde_json::{Value, json};
use std::io::ErrorKind;
use std::net::{IpAddr, Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Weak};
use tbd_protocol::messages::agent_sessions::AgentEventsPollRequest;
use tbd_protocol::messages::ai_bridge::DEFAULT_INSTANCE_PORT_SPAN;
use tbd_protocol::{
    ErrorCode, ProtocolError, RequestEnvelope, ResponseEnvelope, build_openai_tools_json,
    build_openapi_spec_json, resolve_tool_or_method,
};

const MCP_SESSION_HEADER: (&str, &str) = ("Mcp-Session-Id", "tbd-3den-local");

struct ServerSlot {
    generation: u64,
    bound_port: Option<u16>,
}

/// Dynamically reconfigurable loopback TCP server embedded inside [`WorldResources`].
pub struct LoopbackHttpServer {
    slot: Mutex<ServerSlot>,
    next_gen: AtomicU64,
}

impl Default for LoopbackHttpServer {
    fn default() -> Self {
        Self::new()
    }
}

impl LoopbackHttpServer {
    /// Creates an unstarted [`LoopbackHttpServer`].
    pub fn new() -> Self {
        Self {
            slot: Mutex::new(ServerSlot {
                generation: 0,
                bound_port: None,
            }),
            next_gen: AtomicU64::new(1),
        }
    }

    /// Starts, rebinds, or stops the loopback HTTP listener on `127.0.0.1:<port>`.
    ///
    /// Passing `port = 0` binds an OS-assigned ephemeral loopback port and returns it.
    /// When `auto_port_fallback` is `true` and `port` is already in use by another Arma 3
    /// instance, probes consecutive ports `port..port+16` and binds the first free port.
    pub fn configure(
        &self,
        resources: &Arc<WorldResources>,
        enabled: bool,
        requested_port: u16,
        auto_port_fallback: bool,
    ) -> Result<Option<u16>, ProtocolError> {
        let port = if requested_port == 0 {
            0
        } else {
            bridge_port_override().unwrap_or(requested_port)
        };
        let mut slot = self.slot.lock();
        if !enabled {
            let old_port = slot.bound_port.take();
            slot.generation = self.next_gen.fetch_add(1, Ordering::SeqCst);
            resources.bridge_rpc.set_bound_port(None);
            if let Some(p) = old_port {
                wake_listener(p);
            }
            return Ok(None);
        }

        if port != 0
            && let Some(bound) = slot.bound_port
            && (bound == port
                || (auto_port_fallback
                    && bound >= port
                    && bound < port.saturating_add(DEFAULT_INSTANCE_PORT_SPAN)))
        {
            return Ok(Some(bound));
        }

        let old_port = slot.bound_port.take();
        let new_gen = self.next_gen.fetch_add(1, Ordering::SeqCst);
        slot.generation = new_gen;
        if let Some(p) = old_port {
            wake_listener(p);
        }

        let listener = bind_loopback_listener(port, auto_port_fallback)?;
        let actual_port = listener
            .local_addr()
            .map_err(|e| ProtocolError::new(ErrorCode::InternalError, e.to_string()))?
            .port();

        slot.bound_port = Some(actual_port);
        resources.bridge_rpc.set_bound_port(Some(actual_port));

        let weak_res: Weak<WorldResources> = Arc::downgrade(resources);
        std::thread::Builder::new()
            .name(format!("tbd-ai-bridge-{actual_port}"))
            .spawn(move || accept_loop(listener, weak_res, new_gen))
            .map_err(|e| {
                ProtocolError::new(
                    ErrorCode::InternalError,
                    format!("failed to spawn loopback server thread: {e}"),
                )
            })?;

        Ok(Some(actual_port))
    }

    /// Stops the listener when dropping or shutting down.
    pub fn stop(&self) {
        let mut slot = self.slot.lock();
        let old = slot.bound_port.take();
        slot.generation = self.next_gen.fetch_add(1, Ordering::SeqCst);
        if let Some(p) = old {
            wake_listener(p);
        }
    }

    fn current_generation(&self) -> u64 {
        self.slot.lock().generation
    }
}

fn bind_loopback_listener(
    port: u16,
    auto_port_fallback: bool,
) -> Result<TcpListener, ProtocolError> {
    if port == 0 || !auto_port_fallback {
        let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port);
        return TcpListener::bind(addr).map_err(|e| {
            ProtocolError::new(
                ErrorCode::InternalError,
                format!("failed to bind loopback bridge on 127.0.0.1:{port}: {e}"),
            )
        });
    }

    let mut last_err = None;
    for offset in 0..DEFAULT_INSTANCE_PORT_SPAN {
        let Some(candidate) = port.checked_add(offset) else {
            break;
        };
        let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), candidate);
        match TcpListener::bind(addr) {
            Ok(listener) => return Ok(listener),
            Err(err) if err.kind() == ErrorKind::AddrInUse => {
                last_err = Some(err);
            }
            Err(err) => {
                return Err(ProtocolError::new(
                    ErrorCode::InternalError,
                    format!("failed to bind loopback bridge on 127.0.0.1:{candidate}: {err}"),
                ));
            }
        }
    }

    let end = port.saturating_add(DEFAULT_INSTANCE_PORT_SPAN - 1);
    let reason = last_err
        .map(|e| e.to_string())
        .unwrap_or_else(|| "no ports available".to_string());
    Err(ProtocolError::new(
        ErrorCode::InternalError,
        format!("failed to bind loopback bridge on 127.0.0.1:{port}..={end}: {reason}"),
    ))
}

fn wake_listener(port: u16) {
    let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port);
    let _ = TcpStream::connect_timeout(&addr, std::time::Duration::from_millis(80));
}

fn accept_loop(listener: TcpListener, weak_res: Weak<WorldResources>, generation: u64) {
    for incoming in listener.incoming() {
        let Some(res) = weak_res.upgrade() else {
            break;
        };
        if res.http_server.current_generation() != generation {
            break;
        }
        let Ok(mut stream) = incoming else {
            continue;
        };
        std::thread::spawn(move || {
            let _ = serve_client(&res, &mut stream);
            let _ = stream.shutdown(Shutdown::Both);
        });
    }
}

fn serve_client(resources: &Arc<WorldResources>, stream: &mut TcpStream) -> std::io::Result<()> {
    let req = match read_http_request(stream) {
        Ok(r) => r,
        Err(msg) => {
            let body =
                serde_json::to_string(&ResponseEnvelope::err(ErrorCode::InvalidRequest, msg, None))
                    .unwrap_or_default();
            return write_http_json(stream, 400, "Bad Request", &body, &[]);
        }
    };

    if req.method == "OPTIONS" {
        return write_http_empty(stream, 204, "No Content", &[MCP_SESSION_HEADER]);
    }

    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/status") => {
            let res = dispatch_direct(resources, "ai_bridge.status", json!({}));
            send_result_json(stream, res)
        }
        ("GET", "/openapi.json") => {
            let port = resources.bridge_rpc.active_port();
            let doc = build_openapi_spec_json(&resources.external_tools.full_catalog(), port);
            let text = serde_json::to_string_pretty(&doc).unwrap_or_default();
            write_http_json(stream, 200, "OK", &text, &[])
        }
        ("GET", "/tools/openai.json") => {
            let doc = build_openai_tools_json(&resources.external_tools.full_catalog());
            let text = serde_json::to_string_pretty(&doc).unwrap_or_default();
            write_http_json(stream, 200, "OK", &text, &[])
        }
        ("GET", "/events/wait") | ("GET", "/ask_wait") => {
            let after_seq = req
                .query
                .get("after")
                .or_else(|| req.query.get("after_seq"))
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(0);
            let timeout_ms = req
                .query
                .get("timeout_ms")
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(15_000);
            let resp = resources.ask_events.wait(after_seq, timeout_ms);
            let body = serde_json::to_string(&resp).unwrap_or_default();
            write_http_json(stream, 200, "OK", &body, &[])
        }
        ("GET", "/agents/events/wait") => {
            let after_seq = req
                .query
                .get("after")
                .or_else(|| req.query.get("after_seq"))
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(0);
            let live_session_id = req
                .query
                .get("live_session_id")
                .and_then(|s| s.parse::<u32>().ok());
            let timeout_ms = req
                .query
                .get("timeout_ms")
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(15_000);
            let resp = resources.agent_host.poll_events(&AgentEventsPollRequest {
                after_seq,
                live_session_id,
                timeout_ms,
            });
            let body = serde_json::to_string(&resp).unwrap_or_default();
            write_http_json(stream, 200, "OK", &body, &[])
        }
        ("POST", "/mcp") => match handle_mcp_jsonrpc(resources, &req.body) {
            Ok(None) => write_http_empty(stream, 202, "Accepted", &[MCP_SESSION_HEADER]),
            Ok(Some(resp_val)) => {
                let text = serde_json::to_string(&resp_val).unwrap_or_default();
                let accept = req.headers.get("accept").map(String::as_str).unwrap_or("");
                if accept.contains("text/event-stream") && !accept.contains("application/json") {
                    write_http_sse_message(stream, &text, &[MCP_SESSION_HEADER])
                } else {
                    write_http_json(stream, 200, "OK", &text, &[MCP_SESSION_HEADER])
                }
            }
            Err(err_msg) => {
                let err_json = serde_json::to_string(&json!({
                    "jsonrpc": "2.0",
                    "id": Value::Null,
                    "error": { "code": -32700, "message": err_msg }
                }))
                .unwrap_or_default();
                write_http_json(stream, 400, "Bad Request", &err_json, &[MCP_SESSION_HEADER])
            }
        },
        ("GET", "/mcp") => {
            let accept = req.headers.get("accept").map(String::as_str).unwrap_or("");
            if accept.contains("text/event-stream") {
                stream_mcp_notifications(resources, stream)
            } else {
                write_http_empty(stream, 405, "Method Not Allowed", &[MCP_SESSION_HEADER])
            }
        }
        ("DELETE", "/mcp") => write_http_empty(stream, 200, "OK", &[MCP_SESSION_HEADER]),
        ("POST", "/rpc") => {
            let env: RequestEnvelope = match serde_json::from_slice(&req.body) {
                Ok(e) => e,
                Err(e) => {
                    let body = serde_json::to_string(&ResponseEnvelope::err(
                        ErrorCode::InvalidRequest,
                        format!("invalid RequestEnvelope JSON: {e}"),
                        None,
                    ))
                    .unwrap_or_default();
                    return write_http_json(stream, 400, "Bad Request", &body, &[]);
                }
            };
            let canonical = resolve_tool_or_method(&env.method);
            let out_env = match dispatch_direct(resources, &canonical, env.params) {
                Ok(data) => ResponseEnvelope::ok(data, env.request_id),
                Err(err) => ResponseEnvelope::err(err.code, err.message, env.request_id),
            };
            let status = if out_env.ok { 200 } else { 400 };
            let text = serde_json::to_string(&out_env).unwrap_or_default();
            write_http_json(
                stream,
                status,
                if out_env.ok { "OK" } else { "Bad Request" },
                &text,
                &[],
            )
        }
        ("POST", dynamic_rpc) if dynamic_rpc.starts_with("/rpc/") => {
            let raw_name = &dynamic_rpc["/rpc/".len()..];
            let canonical = resolve_tool_or_method(raw_name);
            let params: Value = if req.body.is_empty() {
                json!({})
            } else {
                match serde_json::from_slice(&req.body) {
                    Ok(v) => v,
                    Err(e) => {
                        let body = serde_json::to_string(&ResponseEnvelope::err(
                            ErrorCode::InvalidRequest,
                            format!("invalid JSON body: {e}"),
                            None,
                        ))
                        .unwrap_or_default();
                        return write_http_json(stream, 400, "Bad Request", &body, &[]);
                    }
                }
            };
            let res = dispatch_direct(resources, &canonical, params);
            send_result_json(stream, res)
        }
        _ => {
            let body = serde_json::to_string(&ResponseEnvelope::err(
                ErrorCode::NotFound,
                format!("unknown HTTP route '{} {}'", req.method, req.path),
                None,
            ))
            .unwrap_or_default();
            write_http_json(stream, 404, "Not Found", &body, &[])
        }
    }
}

fn send_result_json(
    stream: &mut TcpStream,
    res: Result<Value, ProtocolError>,
) -> std::io::Result<()> {
    match res {
        Ok(val) => {
            let env = ResponseEnvelope::ok(val, None);
            let text = serde_json::to_string(&env).unwrap_or_default();
            write_http_json(stream, 200, "OK", &text, &[])
        }
        Err(err) => {
            let code = match err.code {
                ErrorCode::SubsystemUnavailable => 503,
                ErrorCode::NotFound => 404,
                _ => 400,
            };
            let env = ResponseEnvelope::err(err.code, err.message, None);
            let text = serde_json::to_string(&env).unwrap_or_default();
            write_http_json(stream, code, "Error", &text, &[])
        }
    }
}

/// Idle interval between SSE keepalive comments on `GET /mcp`.
const MCP_STREAM_KEEPALIVE_MS: u64 = 15_000;

/// Holds a `GET /mcp` SSE stream open and pushes `notifications/tools/list_changed` whenever the
/// external tool registry revision bumps. Ends when the peer disconnects or the server restarts.
fn stream_mcp_notifications(
    resources: &Arc<WorldResources>,
    stream: &mut TcpStream,
) -> std::io::Result<()> {
    let generation = resources.http_server.current_generation();
    write_http_sse_stream_headers(stream, &[MCP_SESSION_HEADER])?;
    let notification = json!({
        "jsonrpc": "2.0",
        "method": "notifications/tools/list_changed"
    })
    .to_string();
    let mut revision = resources.external_tools.snapshot().revision;
    while resources.http_server.current_generation() == generation {
        let next = resources
            .external_tools
            .wait_changed(revision, MCP_STREAM_KEEPALIVE_MS)
            .revision;
        if next == revision {
            write_sse_keepalive(stream)?;
        } else {
            revision = next;
            write_sse_event(stream, &notification)?;
        }
    }
    Ok(())
}
