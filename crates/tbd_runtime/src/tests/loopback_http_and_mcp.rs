//! Integration tests exercising the loopback HTTP/1.1 server (`/status`, `/mcp`, `/rpc`,
//! `/openapi.json`, `/events/wait`, `/agents/events/wait`).

use crate::{DbConfig, Runtime};
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static HTTP_TEST_SEQ: AtomicU64 = AtomicU64::new(1);

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let id = HTTP_TEST_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/test-runs/tbd_runtime")
            .join(format!("http_{}_{}", std::process::id(), id));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn http_exchange(port: u16, method: &str, path: &str, body: &str) -> (u16, String) {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    let req = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nAccept: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(req.as_bytes()).unwrap();
    let mut buf = String::new();
    stream.read_to_string(&mut buf).unwrap();
    let (hdr, body_str) = buf.split_once("\r\n\r\n").unwrap();
    let status = hdr
        .lines()
        .next()
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap()
        .parse::<u16>()
        .unwrap();
    (status, body_str.to_string())
}

#[test]
fn loopback_http_serves_status_mcp_tools_rpc_and_agent_events() {
    let tmp = TempDir::new();
    let runtime = Runtime::new(DbConfig {
        root_dir: tmp.0.clone(),
        max_db_bytes: 16 * 1024 * 1024,
    });

    let cfg = runtime
        .dispatch_direct("ai_bridge.configure", json!({ "enabled": true, "port": 0 }))
        .unwrap();
    let port = cfg["port"].as_u64().unwrap() as u16;
    assert!(port > 0);
    assert_eq!(cfg["server_running"], true);

    let (code, status_body) = http_exchange(port, "GET", "/status", "");
    assert_eq!(code, 200);
    let status_val: Value = serde_json::from_str(&status_body).unwrap();
    assert_eq!(status_val["ok"], true);
    assert_eq!(status_val["data"]["port"], port);

    let (mcp_code, mcp_body) = http_exchange(
        port,
        "POST",
        "/mcp",
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#,
    );
    assert_eq!(mcp_code, 200);
    let mcp_val: Value = serde_json::from_str(&mcp_body).unwrap();
    assert!(mcp_val["result"]["tools"].as_array().unwrap().len() >= 30);

    let (rpc_code, rpc_body) = http_exchange(port, "POST", "/rpc/agents_list_providers", "{}");
    assert_eq!(rpc_code, 200);
    let rpc_val: Value = serde_json::from_str(&rpc_body).unwrap();
    assert_eq!(rpc_val["ok"], true);
    assert_eq!(rpc_val["data"]["providers"].as_array().unwrap().len(), 7);

    let (ev_code, ev_body) =
        http_exchange(port, "GET", "/agents/events/wait?after=0&timeout_ms=0", "");
    assert_eq!(ev_code, 200);
    let ev_val: Value = serde_json::from_str(&ev_body).unwrap();
    assert_eq!(ev_val["has_new"], false);
}
