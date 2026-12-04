//! External mod tool registry, `ext.*` dispatch to SQF, and MCP `list_changed` push.

use crate::{DbConfig, Runtime};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

static EXT_TEST_SEQ: AtomicU64 = AtomicU64::new(1);

struct TempRuntime {
    runtime: Runtime,
    dir: PathBuf,
}

impl TempRuntime {
    fn new() -> Self {
        let id = EXT_TEST_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/test-runs/tbd_runtime")
            .join(format!("ext_{}_{}", std::process::id(), id));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let runtime = Runtime::new(DbConfig {
            root_dir: dir.clone(),
            max_db_bytes: 16 * 1024 * 1024,
        });
        Self { runtime, dir }
    }
}

impl Drop for TempRuntime {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn tool(name: &str) -> Value {
    json!({
        "name": name,
        "description": "Spawn an IED",
        "input_schema": { "type": "object", "properties": { "pos": { "type": "array" } } },
        "timeout_s": 5,
        "source": "runtime"
    })
}

#[test]
fn set_external_tools_bumps_revision_only_on_change_and_rejects_invalid() {
    let t = TempRuntime::new();
    let rt = &t.runtime;

    let first = rt
        .dispatch_direct(
            "ai_bridge.set_external_tools",
            json!({ "tools": [tool("ofcra_spawn_ied"), tool("Bad-Name"),
                { "name": "no_schema", "description": "x", "input_schema": {} }] }),
        )
        .unwrap();
    assert_eq!(first["revision"], 1);
    assert_eq!(first["changed"], true);
    assert_eq!(first["rejected"].as_array().unwrap().len(), 2);

    let same = rt
        .dispatch_direct(
            "ai_bridge.set_external_tools",
            json!({ "tools": [tool("ofcra_spawn_ied")] }),
        )
        .unwrap();
    assert_eq!(same["revision"], 1);
    assert_eq!(same["changed"], false);

    let listed = rt
        .dispatch_direct("ai_bridge.list_external_tools", json!({}))
        .unwrap();
    assert_eq!(listed["tools"][0]["name"], "ofcra_spawn_ied");

    let waited = rt
        .dispatch_direct(
            "ai_bridge.wait_tools_changed",
            json!({ "since_revision": 1, "timeout_ms": 0 }),
        )
        .unwrap();
    assert_eq!(waited["revision"], 1);

    let cleared = rt
        .dispatch_direct("ai_bridge.set_external_tools", json!({ "tools": [] }))
        .unwrap();
    assert_eq!(cleared["revision"], 2);
}

#[test]
fn ext_call_runs_through_invoke_external_tool_sqf_job() {
    let t = TempRuntime::new();
    let rt = t.runtime.clone();

    let unknown = rt.dispatch_direct("ext.nope", json!({})).unwrap_err();
    assert!(unknown.message.contains("not registered"));

    rt.dispatch_direct(
        "ai_bridge.set_external_tools",
        json!({ "tools": [tool("ofcra_spawn_ied")] }),
    )
    .unwrap();

    // A poll marks the SQF drain loop as alive so `call_sqf` queues instead of failing fast.
    rt.dispatch_direct("ai_bridge.poll", json!({})).unwrap();
    let caller = rt.clone();
    let handle = std::thread::spawn(move || {
        caller.dispatch_direct("ext.ofcra_spawn_ied", json!({ "pos": [1, 2, 0] }))
    });

    let deadline = Instant::now() + Duration::from_secs(5);
    let job = loop {
        let polled = rt.dispatch_direct("ai_bridge.poll", json!({})).unwrap();
        if polled["job"].is_object() {
            break polled["job"].clone();
        }
        assert!(Instant::now() < deadline, "no SQF job queued");
        std::thread::sleep(Duration::from_millis(5));
    };
    assert_eq!(job["method"], "invoke_external_tool");
    assert_eq!(job["params"]["tool"], "ofcra_spawn_ied");
    assert_eq!(job["params"]["args"]["pos"], json!([1, 2, 0]));

    rt.dispatch_direct(
        "ai_bridge.complete",
        json!({ "request_id": job["request_id"], "ok": true, "data": { "spawned": true } }),
    )
    .unwrap();
    let result = handle.join().unwrap().unwrap();
    assert_eq!(result["spawned"], true);
}

#[test]
fn mcp_lists_external_tools_and_pushes_list_changed_over_sse() {
    let t = TempRuntime::new();
    let rt = &t.runtime;
    let cfg = rt
        .dispatch_direct("ai_bridge.configure", json!({ "enabled": true, "port": 0 }))
        .unwrap();
    let port = cfg["port"].as_u64().unwrap() as u16;

    let mut sse = TcpStream::connect(("127.0.0.1", port)).unwrap();
    sse.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    sse.write_all(
        format!(
            "GET /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAccept: text/event-stream\r\nContent-Length: 0\r\n\r\n"
        )
        .as_bytes(),
    )
    .unwrap();
    let mut reader = BufReader::new(sse);
    let mut status = String::new();
    reader.read_line(&mut status).unwrap();
    assert!(status.contains("200"), "{status}");
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        if line == "\r\n" {
            break;
        }
    }

    rt.dispatch_direct(
        "ai_bridge.set_external_tools",
        json!({ "tools": [tool("ofcra_spawn_ied")] }),
    )
    .unwrap();

    let mut data_line = String::new();
    while !data_line.starts_with("data:") {
        data_line.clear();
        reader.read_line(&mut data_line).unwrap();
    }
    assert!(data_line.contains("notifications/tools/list_changed"));

    let listed = crate::transport::mcp_jsonrpc_adapter::handle_mcp_jsonrpc(
        rt.resources(),
        br#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#,
    )
    .unwrap()
    .unwrap();
    let names: Vec<&str> = listed["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|t| t["name"].as_str())
        .collect();
    assert!(names.contains(&"ext_ofcra_spawn_ied"));
    assert!(names.contains(&"terrain_check_los"));
}
