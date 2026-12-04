//! Unit tests for `tbd_mcp` newline-JSON and Content-Length framing and CLI parsing.

use crate::cli::parse_cli_args;
use crate::stdio::run_stdio_mcp_loop;
use serde_json::Value;
use std::io::Cursor;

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
    let mut reader = Cursor::new(input.as_bytes().to_vec());
    let mut output = Vec::new();
    run_stdio_mcp_loop(&mut reader, &mut output, 1).unwrap();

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
    let mut reader = Cursor::new(framed.into_bytes());
    let mut output = Vec::new();
    run_stdio_mcp_loop(&mut reader, &mut output, 1).unwrap();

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
    let mut reader = Cursor::new(input.as_bytes().to_vec());
    let mut output = Vec::new();
    run_stdio_mcp_loop(&mut reader, &mut output, 1).unwrap();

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
