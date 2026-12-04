//! Minimal, zero-dependency HTTP/1.1 wire framing over `std::net::TcpStream`
//! strictly scoped to loopback (`127.0.0.1` / `localhost`) endpoints.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream};
use std::time::Duration;

/// Maximum inbound HTTP request size accepted by the loopback bridge (16 MiB).
pub const MAX_HTTP_BODY_BYTES: usize = 16 * 1024 * 1024;

/// Parsed inbound HTTP/1.1 request.
#[derive(Debug, Clone)]
pub struct HttpRequest {
    /// Uppercase HTTP verb (`"GET"`, `"POST"`, `"OPTIONS"`, `"DELETE"`).
    pub method: String,
    /// Path component without query string (for example `"/events/wait"`).
    pub path: String,
    /// Parsed URL query parameters (`key -> value`).
    pub query: HashMap<String, String>,
    /// Lowercase header map.
    pub headers: HashMap<String, String>,
    /// Raw request body bytes.
    pub body: Vec<u8>,
}

/// Reads a single HTTP/1.1 request from `stream`, supporting `Content-Length` and
/// `Transfer-Encoding: chunked`.
pub fn read_http_request(stream: &mut TcpStream) -> Result<HttpRequest, String> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let mut buf = Vec::with_capacity(4096);
    let mut chunk = [0_u8; 4096];
    let header_end = loop {
        if let Some(pos) = find_subslice(&buf, b"\r\n\r\n") {
            break pos + 4;
        }
        if buf.len() > 65_536 {
            return Err("HTTP header exceeded 64 KiB".to_string());
        }
        let n = stream
            .read(&mut chunk)
            .map_err(|e| format!("socket read error: {e}"))?;
        if n == 0 {
            return Err("connection closed before HTTP headers completed".to_string());
        }
        buf.extend_from_slice(&chunk[..n]);
    };

    let header_text = String::from_utf8_lossy(&buf[..header_end - 4]);
    let mut lines = header_text.split("\r\n");
    let req_line = lines
        .next()
        .ok_or_else(|| "missing HTTP request line".to_string())?;
    let mut req_parts = req_line.split_whitespace();
    let method = req_parts
        .next()
        .ok_or_else(|| "missing HTTP method".to_string())?
        .to_ascii_uppercase();
    let raw_target = req_parts
        .next()
        .ok_or_else(|| "missing HTTP target".to_string())?;

    let (path, query) = split_path_and_query(raw_target);

    let mut headers = HashMap::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }

    let body = if headers
        .get("transfer-encoding")
        .is_some_and(|v| v.to_ascii_lowercase().contains("chunked"))
    {
        read_chunked_body(stream, &buf[header_end..])?
    } else {
        let content_len = headers
            .get("content-length")
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0);
        if content_len > MAX_HTTP_BODY_BYTES {
            return Err("Content-Length exceeds maximum allowed limit".to_string());
        }
        let mut body = Vec::with_capacity(content_len);
        let already = &buf[header_end..];
        let take = already.len().min(content_len);
        body.extend_from_slice(&already[..take]);
        while body.len() < content_len {
            let n = stream
                .read(&mut chunk)
                .map_err(|e| format!("body read error: {e}"))?;
            if n == 0 {
                break;
            }
            let needed = content_len - body.len();
            body.extend_from_slice(&chunk[..n.min(needed)]);
        }
        body
    };

    Ok(HttpRequest {
        method,
        path,
        query,
        headers,
        body,
    })
}

/// Writes an HTTP/1.1 JSON response with permissive local CORS headers.
pub fn write_http_json(
    stream: &mut TcpStream,
    status_code: u16,
    status_text: &str,
    json_body: &str,
    extra_headers: &[(&str, &str)],
) -> std::io::Result<()> {
    let bytes = json_body.as_bytes();
    let mut hdr = format!(
        "HTTP/1.1 {status_code} {status_text}\r\n\
         Content-Type: application/json; charset=utf-8\r\n\
         Content-Length: {}\r\n\
         Access-Control-Allow-Origin: *\r\n\
         Access-Control-Allow-Methods: GET, POST, DELETE, OPTIONS\r\n\
         Access-Control-Allow-Headers: Content-Type, Accept, Mcp-Session-Id\r\n\
         Access-Control-Expose-Headers: Mcp-Session-Id\r\n\
         Connection: close\r\n",
        bytes.len()
    );
    for &(k, v) in extra_headers {
        hdr.push_str(&format!("{k}: {v}\r\n"));
    }
    hdr.push_str("\r\n");
    stream.write_all(hdr.as_bytes())?;
    stream.write_all(bytes)?;
    stream.flush()
}

/// Writes an empty HTTP/1.1 status response (such as `202 Accepted` or `204 No Content`).
pub fn write_http_empty(
    stream: &mut TcpStream,
    status_code: u16,
    status_text: &str,
    extra_headers: &[(&str, &str)],
) -> std::io::Result<()> {
    let mut hdr = format!(
        "HTTP/1.1 {status_code} {status_text}\r\n\
         Content-Length: 0\r\n\
         Access-Control-Allow-Origin: *\r\n\
         Access-Control-Allow-Methods: GET, POST, DELETE, OPTIONS\r\n\
         Access-Control-Allow-Headers: Content-Type, Accept, Mcp-Session-Id\r\n\
         Access-Control-Expose-Headers: Mcp-Session-Id\r\n\
         Connection: close\r\n"
    );
    for &(k, v) in extra_headers {
        hdr.push_str(&format!("{k}: {v}\r\n"));
    }
    hdr.push_str("\r\n");
    stream.write_all(hdr.as_bytes())?;
    stream.flush()
}

/// Writes a single Server-Sent Event (`text/event-stream`) message for MCP Streamable HTTP clients.
pub fn write_http_sse_message(
    stream: &mut TcpStream,
    json_data: &str,
    extra_headers: &[(&str, &str)],
) -> std::io::Result<()> {
    let event_frame = format!("event: message\ndata: {json_data}\n\n");
    let bytes = event_frame.as_bytes();
    let mut hdr = format!(
        "HTTP/1.1 200 OK\r\n\
         Content-Type: text/event-stream\r\n\
         Cache-Control: no-cache\r\n\
         Content-Length: {}\r\n\
         Access-Control-Allow-Origin: *\r\n\
         Access-Control-Expose-Headers: Mcp-Session-Id\r\n\
         Connection: close\r\n",
        bytes.len()
    );
    for &(k, v) in extra_headers {
        hdr.push_str(&format!("{k}: {v}\r\n"));
    }
    hdr.push_str("\r\n");
    stream.write_all(hdr.as_bytes())?;
    stream.write_all(bytes)?;
    stream.flush()
}

/// Starts an open-ended `text/event-stream` response (no `Content-Length`) for MCP server pushes.
pub fn write_http_sse_stream_headers(
    stream: &mut TcpStream,
    extra_headers: &[(&str, &str)],
) -> std::io::Result<()> {
    let mut hdr = String::from(
        "HTTP/1.1 200 OK\r\n\
         Content-Type: text/event-stream\r\n\
         Cache-Control: no-cache\r\n\
         Access-Control-Allow-Origin: *\r\n\
         Access-Control-Expose-Headers: Mcp-Session-Id\r\n\
         Connection: close\r\n",
    );
    for &(k, v) in extra_headers {
        hdr.push_str(&format!("{k}: {v}\r\n"));
    }
    hdr.push_str("\r\n");
    stream.write_all(hdr.as_bytes())?;
    stream.flush()
}

/// Writes one SSE `message` event carrying `json_data` on an open stream.
pub fn write_sse_event(stream: &mut TcpStream, json_data: &str) -> std::io::Result<()> {
    stream.write_all(format!("event: message\ndata: {json_data}\n\n").as_bytes())?;
    stream.flush()
}

/// Writes an SSE comment line so idle streams detect closed peers.
pub fn write_sse_keepalive(stream: &mut TcpStream) -> std::io::Result<()> {
    stream.write_all(b": keepalive\n\n")?;
    stream.flush()
}

/// Delivers a JSON `POST` payload strictly to a local loopback `http://127.0.0.1:<port>/<path>`
/// or `http://localhost:<port>/<path>` webhook URL. Non-loopback hosts are rejected.
pub fn post_loopback_webhook(url: &str, json_body: &str) -> Result<u16, String> {
    let rest = url
        .trim()
        .strip_prefix("http://")
        .ok_or_else(|| "webhook URL must start with http://".to_string())?;
    let (authority, path) = match rest.split_once('/') {
        Some((a, p)) => (a, format!("/{p}")),
        None => (rest, "/".to_string()),
    };
    let (host, port_str) = authority
        .split_once(':')
        .ok_or_else(|| "webhook URL must specify an explicit port".to_string())?;
    if host != "127.0.0.1" && !host.eq_ignore_ascii_case("localhost") {
        return Err("webhook host must be 127.0.0.1 or localhost".to_string());
    }
    let port: u16 = port_str
        .parse()
        .map_err(|e| format!("invalid webhook port: {e}"))?;

    let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port);
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_millis(1500))
        .map_err(|e| format!("webhook connect failed: {e}"))?;
    let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));

    let body_bytes = json_body.as_bytes();
    let req = format!(
        "POST {path} HTTP/1.1\r\n\
         Host: 127.0.0.1:{port}\r\n\
         Content-Type: application/json\r\n\
         Content-Length: {}\r\n\
         Connection: close\r\n\r\n",
        body_bytes.len()
    );
    stream
        .write_all(req.as_bytes())
        .and_then(|_| stream.write_all(body_bytes))
        .map_err(|e| format!("webhook write failed: {e}"))?;

    let mut resp = [0_u8; 256];
    let n = stream
        .read(&mut resp)
        .map_err(|e| format!("webhook read failed: {e}"))?;
    let line = String::from_utf8_lossy(&resp[..n]);
    let code = line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(200);
    Ok(code)
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn split_path_and_query(raw_target: &str) -> (String, HashMap<String, String>) {
    let mut query = HashMap::new();
    let (raw_path, raw_q) = match raw_target.split_once('?') {
        Some((p, q)) => (p, Some(q)),
        None => (raw_target, None),
    };
    if let Some(qs) = raw_q {
        for pair in qs.split('&') {
            if pair.is_empty() {
                continue;
            }
            match pair.split_once('=') {
                Some((k, v)) => {
                    query.insert(percent_decode(k), percent_decode(v));
                }
                None => {
                    query.insert(percent_decode(pair), String::new());
                }
            }
        }
    }
    (raw_path.to_string(), query)
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
        } else if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(h), Some(l)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((h << 4) | l);
                i += 3;
                continue;
            }
            out.push(bytes[i]);
            i += 1;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn read_chunked_body(stream: &mut TcpStream, initial: &[u8]) -> Result<Vec<u8>, String> {
    let mut raw = initial.to_vec();
    let mut out = Vec::new();
    let mut cursor = 0;
    let mut tmp = [0_u8; 4096];

    loop {
        let rel_end = loop {
            if let Some(pos) = find_subslice(&raw[cursor..], b"\r\n") {
                break pos;
            }
            let n = stream
                .read(&mut tmp)
                .map_err(|e| format!("chunk header read failed: {e}"))?;
            if n == 0 {
                return Err("unexpected EOF in chunked body".to_string());
            }
            raw.extend_from_slice(&tmp[..n]);
        };
        let line_end = cursor + rel_end;
        let size_str = String::from_utf8_lossy(&raw[cursor..line_end]);
        let hex_part = size_str.split(';').next().unwrap_or("").trim();
        let chunk_len = usize::from_str_radix(hex_part, 16)
            .map_err(|e| format!("invalid chunk size '{hex_part}': {e}"))?;
        cursor = line_end + 2;

        if chunk_len == 0 {
            break;
        }
        if out.len() + chunk_len > MAX_HTTP_BODY_BYTES {
            return Err("chunked body exceeds size limit".to_string());
        }
        while raw.len() < cursor + chunk_len + 2 {
            let n = stream
                .read(&mut tmp)
                .map_err(|e| format!("chunk data read failed: {e}"))?;
            if n == 0 {
                return Err("unexpected EOF reading chunk payload".to_string());
            }
            raw.extend_from_slice(&tmp[..n]);
        }
        out.extend_from_slice(&raw[cursor..cursor + chunk_len]);
        cursor += chunk_len + 2;
    }

    Ok(out)
}
