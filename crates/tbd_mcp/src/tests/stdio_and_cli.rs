//! Unit tests for `tbd_mcp` newline-JSON and Content-Length framing and CLI parsing.

use crate::cli::parse_cli_args;
use crate::stdio::stdio_framing::FramingMode;
use crate::stdio::tools_changed_watcher::spawn_tools_changed_watcher;
use crate::stdio::{SharedOutput, run_stdio_mcp_loop};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Cursor, Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tbd_protocol::ResponseEnvelope;

fn run_offline(input: &[u8], port: u16) -> Vec<u8> {
    let mut reader = Cursor::new(input.to_vec());
    let output = Arc::new(Mutex::new(SharedOutput {
        writer: Vec::new(),
        framing: None,
    }));
    run_stdio_mcp_loop(&mut reader, &output, port, false).unwrap();
    let out = output.lock().unwrap();
    out.writer.clone()
}

#[test]
fn stdio_loop_handles_newline_jsonrpc_and_offline_tool_call() {
    let input = concat!(
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05"}}"#,
        "\n",
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        "\n",
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
        "\n",
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"ai_bridge_status","arguments":{}}}"#,
        "\n"
    );
    let output = run_offline(input.as_bytes(), 1);

    let lines: Vec<Value> = String::from_utf8(output)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[0]["id"], 1);
    assert_eq!(lines[0]["result"]["serverInfo"]["name"], "tbd-3den-tools");
    assert!(lines[1]["result"]["tools"].as_array().unwrap().len() >= 30);
    assert_eq!(lines[2]["id"], 3);
    assert_eq!(lines[2]["result"]["isError"], true);
}

#[test]
fn stdio_loop_supports_content_length_framing() {
    let body = r#"{"jsonrpc":"2.0","id":9,"method":"ping"}"#;
    let framed = format!("Content-Length: {}\r\n\r\n{body}", body.len());
    let output = run_offline(framed.as_bytes(), 1);

    let text = String::from_utf8(output).unwrap();
    assert!(text.starts_with("Content-Length: "));
    let (_, resp_body) = text.split_once("\r\n\r\n").unwrap();
    let val: Value = serde_json::from_str(resp_body).unwrap();
    assert_eq!(val["id"], 9);
}

#[test]
fn cli_args_parse_port_and_call_subcommand() {
    let args = vec![
        "--port".into(),
        "20001".into(),
        "call".into(),
        "agents_list_providers".into(),
        "{}".into(),
    ];
    let cfg = parse_cli_args(&args).unwrap();
    assert_eq!(cfg.port, 20001);

    let inst_args = vec!["instances".into()];
    let inst_cfg = parse_cli_args(&inst_args).unwrap();
    assert!(matches!(
        inst_cfg.command,
        crate::cli::cli_args::Subcommand::Instances
    ));
}

#[test]
fn stdio_tools_expose_target_port_and_list_instances_offline() {
    let input = concat!(
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#,
        "\n",
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"session_list_instances","arguments":{"start_port":1,"count":1}}}"#,
        "\n"
    );
    let output = run_offline(input.as_bytes(), 1);

    let lines: Vec<Value> = String::from_utf8(output)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let tools = lines[0]["result"]["tools"].as_array().unwrap();
    let eval_tool = tools
        .iter()
        .find(|t| t["name"] == "session_eval_sqf")
        .expect("session_eval_sqf must be listed");
    assert!(eval_tool["inputSchema"]["properties"]["target_port"].is_object());
    assert_eq!(lines[1]["result"]["isError"], false);
    assert!(lines[1]["result"]["structuredContent"]["instances"].is_array());
}

/// Minimal fake bridge answering `ai_bridge.list_external_tools` with one tool and
/// `ai_bridge.wait_tools_changed` with revision 1, then 2, then 2 forever.
fn spawn_fake_bridge() -> u16 {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    let waits = Arc::new(AtomicU64::new(0));
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let waits = Arc::clone(&waits);
            std::thread::spawn(move || {
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut len = 0usize;
                loop {
                    let mut line = String::new();
                    reader.read_line(&mut line).unwrap();
                    if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                        len = v.trim().parse().unwrap();
                    }
                    if line == "\r\n" {
                        break;
                    }
                }
                let mut body = vec![0u8; len];
                reader.read_exact(&mut body).unwrap();
                let req: Value = serde_json::from_slice(&body).unwrap();
                let tools = json!([{
                    "name": "ofcra_spawn_ied",
                    "description": "Spawn an IED",
                    "input_schema": { "type": "object", "properties": {} },
                    "timeout_s": 10,
                    "source": "runtime"
                }]);
                let data = match req["method"].as_str() {
                    Some("ai_bridge.list_external_tools") => {
                        json!({ "revision": 1, "tools": tools })
                    }
                    Some("ai_bridge.wait_tools_changed") => {
                        let n = waits.fetch_add(1, Ordering::SeqCst);
                        if n >= 2 {
                            std::thread::sleep(Duration::from_millis(200));
                        }
                        json!({ "revision": if n == 0 { 1 } else { 2 }, "tools": tools })
                    }
                    _ => json!({}),
                };
                let env = serde_json::to_string(&ResponseEnvelope::ok(data, None)).unwrap();
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{env}",
                    env.len()
                );
                let _ = stream.write_all(resp.as_bytes());
            });
        }
    });
    port
}

#[test]
fn stdio_tools_list_merges_external_tools_from_bridge() {
    let port = spawn_fake_bridge();
    let input = concat!(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#, "\n");
    let output = run_offline(input.as_bytes(), port);
    let line: Value = serde_json::from_slice(output.trim_ascii_end()).unwrap();
    let tools = line["result"]["tools"].as_array().unwrap();
    let ext = tools
        .iter()
        .find(|t| t["name"] == "ext_ofcra_spawn_ied")
        .expect("external tool must be listed");
    assert!(ext["inputSchema"]["properties"]["target_port"].is_object());
    assert!(tools.iter().any(|t| t["name"] == "terrain_check_los"));
}

#[test]
fn watcher_writes_list_changed_once_revision_moves() {
    let port = spawn_fake_bridge();
    let output = Arc::new(Mutex::new(SharedOutput {
        writer: Vec::new(),
        framing: Some(FramingMode::NewlineJson),
    }));
    let stop = Arc::new(AtomicBool::new(false));
    spawn_tools_changed_watcher(port, Arc::clone(&output), Arc::clone(&stop));

    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let text = String::from_utf8(output.lock().unwrap().writer.clone()).unwrap();
        if text.contains("notifications/tools/list_changed") {
            assert_eq!(text.lines().count(), 1, "exactly one notification: {text}");
            break;
        }
        assert!(Instant::now() < deadline, "no list_changed notification");
        std::thread::sleep(Duration::from_millis(20));
    }
    stop.store(true, Ordering::Relaxed);
}
