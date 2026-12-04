//! Zero-dependency loopback HTTP/1.1 exchange against the embedded `tbd_runtime` bridge.

use crate::error::{McpCliError, Result};
use serde_json::Value;
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream};
use std::time::Duration;
use tbd_protocol::{RequestEnvelope, ResponseEnvelope};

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
