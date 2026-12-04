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

#[test]
fn multi_instance_port_fallback_and_instance_discovery() {
    let tmp1 = TempDir::new();
    let tmp2 = TempDir::new();
    let rt1 = Runtime::new(DbConfig {
        root_dir: tmp1.0.clone(),
        max_db_bytes: 16 * 1024 * 1024,
    });
    let rt2 = Runtime::new(DbConfig {
        root_dir: tmp2.0.clone(),
        max_db_bytes: 16 * 1024 * 1024,
    });

    // Bind rt1 on an ephemeral port, then ask rt2 to bind that exact same port with fallback.
    let cfg1 = rt1
        .dispatch_direct(
            "ai_bridge.configure",
            json!({ "enabled": true, "port": 0, "instance_id": "inst_host" }),
        )
        .unwrap();
    let p1 = cfg1["port"].as_u64().unwrap() as u16;
    assert_eq!(cfg1["instance_id"], "inst_host");

    let cfg2 = rt2
        .dispatch_direct(
            "ai_bridge.configure",
            json!({
                "enabled": true,
                "port": p1,
                "auto_port_fallback": true,
                "instance_id": "inst_client"
            }),
        )
        .unwrap();
    let p2 = cfg2["port"].as_u64().unwrap() as u16;
    assert_ne!(p2, p1);
    assert!(p2 > p1 && p2 < p1.saturating_add(16));
    assert_eq!(cfg2["instance_id"], "inst_client");

    let discovered = rt1
        .dispatch_direct(
            "session.list_instances",
            json!({ "start_port": p1, "count": 8 }),
        )
        .unwrap();
    let list = discovered["instances"].as_array().unwrap();
    let ids: Vec<&str> = list
        .iter()
        .filter_map(|v| v["instance_id"].as_str())
        .collect();
    assert!(ids.contains(&"inst_host"));
    assert!(ids.contains(&"inst_client"));
}

#[test]
fn rpt_reader_matches_instance_sentinel_and_tails_incrementally() {
    let tmp = TempDir::new();
    let rpt_other = tmp.0.join("Arma3_x64_other.rpt");
    let rpt_mine = tmp.0.join("Arma3_x64_mine.rpt");
    std::fs::write(
        &rpt_other,
        "10:00:00 [TBD_AI_BRIDGE] instance_id=other_inst port=19833\n10:00:01 [OFCRA] wrong file\n",
    )
    .unwrap();
    std::fs::write(
        &rpt_mine,
        "10:00:00 [TBD_AI_BRIDGE] instance_id=my_inst port=19834\n10:00:01 [OFCRA] [INFO] boot\n10:00:02 Error in expression <1 / 0>\n",
    )
    .unwrap();

    let rt = Runtime::new(DbConfig {
        root_dir: tmp.0.clone(),
        max_db_bytes: 16 * 1024 * 1024,
    });
    rt.dispatch_direct(
        "ai_bridge.configure",
        json!({ "enabled": false, "instance_id": "my_inst" }),
    )
    .unwrap();
    rt.resources()
        .bridge_rpc
        .set_resolved_rpt_path(Some(rpt_mine.clone()));

    let first = rt
        .dispatch_direct("session.read_rpt", json!({ "contains": "[OFCRA]" }))
        .unwrap();
    assert_eq!(first["lines"], json!(["10:00:01 [OFCRA] [INFO] boot"]));
    assert_eq!(
        first["script_errors"],
        json!(["10:00:02 Error in expression <1 / 0>"])
    );
    let offset = first["next_offset"].as_u64().unwrap();

    // Append a new line and verify incremental tailing from since_offset.
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .open(&rpt_mine)
        .unwrap();
    writeln!(file, "10:00:05 [OFCRA] [WARN] [main.intents] rejected").unwrap();

    let second = rt
        .dispatch_direct(
            "session.read_rpt",
            json!({ "since_offset": offset, "contains": "[OFCRA]" }),
        )
        .unwrap();
    assert_eq!(
        second["lines"],
        json!(["10:00:05 [OFCRA] [WARN] [main.intents] rejected"])
    );
    assert!(second["script_errors"].as_array().unwrap().is_empty());
}

#[test]
fn vision_screenshot_encodes_valid_png_and_base64() {
    struct MockWindowSink;
    impl crate::WindowInputSink for MockWindowSink {
        fn send_key(&self, _vk: u16) -> Result<(), String> {
            Ok(())
        }
        fn click_client_fraction(&self, _x: f64, _y: f64, _dbl: bool) -> Result<(), String> {
            Ok(())
        }
        fn capture_rgba(&self) -> Result<(u32, u32, Vec<u8>), String> {
            let w = 8_u32;
            let h = 4_u32;
            let mut rgba = Vec::with_capacity((w * h * 4) as usize);
            for y in 0..h {
                for x in 0..w {
                    rgba.extend_from_slice(&[(x * 30) as u8, (y * 60) as u8, 128, 255]);
                }
            }
            Ok((w, h, rgba))
        }
    }

    let tmp = TempDir::new();
    let rt = Runtime::new(DbConfig {
        root_dir: tmp.0.clone(),
        max_db_bytes: 16 * 1024 * 1024,
    });
    rt.resources()
        .window_input
        .register(std::sync::Arc::new(MockWindowSink));

    let out_file = tmp.0.join("shot.png");
    let res = rt
        .dispatch_direct(
            "vision.screenshot",
            json!({
                "output_path": out_file.display().to_string(),
                "max_width": 4,
                "include_base64": true
            }),
        )
        .unwrap();
    assert_eq!(res["ok"], true);
    assert_eq!(res["width"], 4);
    assert_eq!(res["height"], 2);
    assert!(
        res["image_base64"]
            .as_str()
            .unwrap()
            .starts_with("iVBORw0KGgo")
    );
    let bytes = std::fs::read(&out_file).unwrap();
    assert_eq!(&bytes[..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
}
