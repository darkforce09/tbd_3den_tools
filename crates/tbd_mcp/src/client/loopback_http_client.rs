//! Zero-dependency loopback HTTP/1.1 exchange against the embedded `tbd_runtime` bridge.

use crate::error::{McpCliError, Result};
use serde_json::Value;
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream};
use std::time::Duration;
use tbd_protocol::catalog::{AiToolDescriptor, build_full_catalog};
use tbd_protocol::messages::ai_bridge::{BridgeStatusResponse, ExternalToolsResponse};
use tbd_protocol::messages::session_control::{InstanceSummary, ListInstancesResponse};
use tbd_protocol::{RequestEnvelope, ResponseEnvelope};

/// Probes `127.0.0.1:start_port..start_port+count` via `GET /status` to discover live Arma 3 bridges.
pub(crate) fn discover_loopback_instances(start_port: u16, count: u16) -> ListInstancesResponse {
    let clamped = count.clamp(1, 64);
    let mut instances = Vec::new();
    for offset in 0..clamped {
        let Some(port) = start_port.checked_add(offset) else {
            break;
        };
        if let Some(summary) = probe_instance_status(port) {
            instances.push(summary);
        }
    }
    ListInstancesResponse { instances }
}

fn probe_instance_status(port: u16) -> Option<InstanceSummary> {
    let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port);
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_millis(120)).ok()?;
    let _ = stream.set_read_timeout(Some(Duration::from_millis(250)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(150)));
    let req = format!(
        "GET /status HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAccept: application/json\r\nConnection: close\r\n\r\n"
    );
    stream.write_all(req.as_bytes()).ok()?;
    let mut resp_bytes = Vec::new();
    stream.read_to_end(&mut resp_bytes).ok()?;
    let text = String::from_utf8(resp_bytes).ok()?;
    let (_, body_part) = text.split_once("\r\n\r\n")?;
    let env: ResponseEnvelope = serde_json::from_str(body_part).ok()?;
    if !env.ok {
        return None;
    }
    let status: BridgeStatusResponse = serde_json::from_value(env.data?).ok()?;
    Some(InstanceSummary {
        port: status.port,
        pid: status.pid,
        instance_id: status.instance_id,
        mode: status.mode,
        world_name: status.world_name,
        mission_name: status.mission_name,
        is_server: status.is_server,
        is_multiplayer: status.is_multiplayer,
        client_owner: status.client_owner,
        active_display_idds: status.active_display_idds,
    })
}

/// Performs a `GET` request against `127.0.0.1:<port><path>` and decodes JSON.
pub(crate) fn loopback_get_json(port: u16, path: &str, timeout_ms: u64) -> Result<Value> {
    let raw = loopback_http_exchange(port, "GET", path, "", timeout_ms)?;
    serde_json::from_str(&raw)
        .map_err(|e| McpCliError::Transport(format!("invalid JSON from bridge: {e}")))
}

/// Posts a [`RequestEnvelope`] to `127.0.0.1:<port>/rpc` and decodes [`ResponseEnvelope`].
pub(crate) fn loopback_rpc(
    port: u16,
    method: &str,
    params: Value,
    timeout_ms: u64,
) -> Result<ResponseEnvelope> {
    let req_env = RequestEnvelope {
        method: method.to_string(),
        params,
        request_id: None,
    };
    let body =
        serde_json::to_string(&req_env).map_err(|e| McpCliError::Transport(e.to_string()))?;
    let raw = loopback_http_exchange(port, "POST", "/rpc", &body, timeout_ms)?;
    serde_json::from_str(&raw)
        .map_err(|e| McpCliError::Transport(format!("invalid ResponseEnvelope JSON: {e}")))
}

fn loopback_http_exchange(
    port: u16,
    method: &str,
    path: &str,
    body: &str,
    timeout_ms: u64,
) -> Result<String> {
    let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port);
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_millis(1500))
        .map_err(|e| McpCliError::Transport(format!("connect 127.0.0.1:{port} failed: {e}")))?;
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_read_timeout(Some(Duration::from_millis(timeout_ms.max(1000))));

    let bytes = body.as_bytes();
    let req = format!(
        "{method} {path} HTTP/1.1\r\n\
         Host: 127.0.0.1:{port}\r\n\
         Content-Type: application/json\r\n\
         Accept: application/json\r\n\
         Content-Length: {}\r\n\
         Connection: close\r\n\r\n",
        bytes.len()
    );
    stream
        .write_all(req.as_bytes())
        .and_then(|_| stream.write_all(bytes))
        .and_then(|_| stream.flush())
        .map_err(|e| McpCliError::Transport(format!("socket write failed: {e}")))?;

    let mut resp_bytes = Vec::new();
    stream
        .read_to_end(&mut resp_bytes)
        .map_err(|e| McpCliError::Transport(format!("socket read failed: {e}")))?;
    let text = String::from_utf8_lossy(&resp_bytes);
    let (_, body_part) = text
        .split_once("\r\n\r\n")
        .ok_or_else(|| McpCliError::Transport("malformed HTTP response from bridge".to_string()))?;
    Ok(body_part.to_string())
}

/// Static tool catalog plus the external mod tools registered on the bridge at `port`.
/// Falls back to the static catalog when the bridge is unreachable.
pub(crate) fn fetch_tool_catalog(port: u16) -> Vec<AiToolDescriptor> {
    build_full_catalog(
        &fetch_external_tools(port)
            .map(|r| r.tools)
            .unwrap_or_default(),
    )
}

/// Reads the external tool registry of the bridge at `port`.
pub(crate) fn fetch_external_tools(port: u16) -> Result<ExternalToolsResponse> {
    let env = loopback_rpc(port, "ai_bridge.list_external_tools", Value::Null, 2000)?;
    parse_external_tools(env)
}

/// Long-polls the bridge at `port` until its external tool revision differs from `since_revision`.
pub(crate) fn wait_external_tools_changed(
    port: u16,
    since_revision: u64,
    timeout_ms: u64,
) -> Result<ExternalToolsResponse> {
    let params = serde_json::json!({ "since_revision": since_revision, "timeout_ms": timeout_ms });
    let env = loopback_rpc(
        port,
        "ai_bridge.wait_tools_changed",
        params,
        timeout_ms + 5000,
    )?;
    parse_external_tools(env)
}

fn parse_external_tools(env: ResponseEnvelope) -> Result<ExternalToolsResponse> {
    if !env.ok {
        return Err(McpCliError::Transport(format!(
            "bridge rejected external tool query: {:?}",
            env.error
        )));
    }
    serde_json::from_value(env.data.unwrap_or(Value::Null))
        .map_err(|e| McpCliError::Transport(format!("invalid external tool list: {e}")))
}
