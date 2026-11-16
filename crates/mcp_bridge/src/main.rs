//! Standalone `stdio` Model Context Protocol (MCP) JSON-RPC 2.0 server and
//! zero-Python CLI client (`tbd_mcp` / `tbd_mcp.exe`) connecting any AI agent
//! to `tbd_3den_tools_x64.dll` over `127.0.0.1:19833`.

#![deny(missing_docs)]

use serde_json::{json, Value};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream};
use std::time::Duration;
use tbd_protocol::subsystems::ai_bridge::DEFAULT_BRIDGE_PORT;
use tbd_protocol::{
    build_mcp_tools_json, build_openai_tools_json, build_openapi_spec_json, resolve_tool_or_method,
    RequestEnvelope, ResponseEnvelope,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FramingMode {
    NewlineJson,
    ContentLength,
}

#[derive(Debug, Clone)]
struct CliConfig {
    port: u16,
    command: Subcommand,
}

#[derive(Debug, Clone)]
enum Subcommand {
    StdioMcp,
    Status,
    Tools { openai: bool, openapi: bool },
    Call { method: String, params: Value },
    WaitEvents { after_seq: u64, timeout_ms: u64 },
    Help,
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cfg = match parse_cli_args(&args) {
        Ok(c) => c,
        Err(msg) => {
            eprintln!("error: {msg}");
            std::process::exit(2);
        }
    };

    match cfg.command {
        Subcommand::StdioMcp => {
            let stdin = io::stdin();
            let stdout = io::stdout();
            let mut reader = BufReader::new(stdin.lock());
            let mut writer = stdout.lock();
            if let Err(e) = run_stdio_mcp_loop(&mut reader, &mut writer, cfg.port) {
                eprintln!("[tbd_mcp] fatal stdio error: {e}");
                std::process::exit(1);
            }
        }
        Subcommand::Status => match loopback_get_json(cfg.port, "/status", 3000) {
            Ok(val) => {
                let _ = writeln!(
                    io::stdout().lock(),
                    "{}",
                    serde_json::to_string_pretty(&val).unwrap_or_default()
                );
            }
            Err(err) => {
                let out = json!({
                    "ok": false,
                    "bridge_reachable": false,
                    "port": cfg.port,
                    "message": err
                });
                let _ = writeln!(
                    io::stdout().lock(),
                    "{}",
                    serde_json::to_string_pretty(&out).unwrap_or_default()
                );
                std::process::exit(1);
            }
        },
        Subcommand::Tools { openai, openapi } => {
            let doc = if openapi {
                build_openapi_spec_json(cfg.port)
            } else if openai {
                build_openai_tools_json()
            } else {
                json!({ "tools": build_mcp_tools_json() })
            };
            let _ = writeln!(
                io::stdout().lock(),
                "{}",
                serde_json::to_string_pretty(&doc).unwrap_or_default()
            );
        }
        Subcommand::Call { method, params } => {
            let canonical = resolve_tool_or_method(&method);
            match loopback_rpc(cfg.port, &canonical, params, 30_000) {
                Ok(env) => {
                    let _ = writeln!(
                        io::stdout().lock(),
                        "{}",
                        serde_json::to_string_pretty(&env).unwrap_or_default()
                    );
                    if !env.ok {
                        std::process::exit(1);
                    }
                }
                Err(err) => {
                    eprintln!("error: {err}");
                    std::process::exit(1);
                }
            }
        }
        Subcommand::WaitEvents {
            after_seq,
            timeout_ms,
        } => {
            let path = format!("/events/wait?after={after_seq}&timeout_ms={timeout_ms}");
            match loopback_get_json(cfg.port, &path, timeout_ms + 3000) {
                Ok(val) => {
                    let _ = writeln!(
                        io::stdout().lock(),
                        "{}",
                        serde_json::to_string_pretty(&val).unwrap_or_default()
                    );
                }
                Err(err) => {
                    eprintln!("error: {err}");
                    std::process::exit(1);
                }
            }
        }
        Subcommand::Help => {
            print_usage();
        }
    }
}

fn parse_cli_args(args: &[String]) -> Result<CliConfig, String> {
    let mut port = std::env::var("TBD_AI_BRIDGE_PORT")
        .ok()
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(DEFAULT_BRIDGE_PORT);

    if let Ok(url) = std::env::var("TBD_AI_BRIDGE_URL") {
        if let Some(p) = extract_port_from_url(&url) {
            port = p;
        }
    }

    let mut positional = Vec::new();
    let mut openai = false;
    let mut openapi = false;
    let mut after_seq = 0_u64;
    let mut timeout_ms = 15_000_u64;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" | "help" => {
                return Ok(CliConfig {
                    port,
                    command: Subcommand::Help,
                });
            }
            "--port" | "-p" => {
                i += 1;
                let s = args.get(i).ok_or("--port requires a port number")?;
                port = s
                    .parse()
                    .map_err(|e| format!("invalid --port '{s}': {e}"))?;
            }
            "--url" => {
                i += 1;
                let s = args.get(i).ok_or("--url requires a loopback URL")?;
                port = extract_port_from_url(s)
                    .ok_or_else(|| format!("could not extract port from URL '{s}'"))?;
            }
            "--openai" => openai = true,
            "--openapi" => openapi = true,
            "--after" => {
                i += 1;
                let s = args.get(i).ok_or("--after requires a sequence integer")?;
                after_seq = s.parse().map_err(|e| format!("invalid --after: {e}"))?;
            }
            "--timeout-ms" => {
                i += 1;
                let s = args.get(i).ok_or("--timeout-ms requires milliseconds")?;
                timeout_ms = s
                    .parse()
                    .map_err(|e| format!("invalid --timeout-ms: {e}"))?;
            }
            other => positional.push(other.to_string()),
        }
        i += 1;
    }

    let command = match positional.first().map(String::as_str) {
        None | Some("stdio") | Some("mcp") => Subcommand::StdioMcp,
        Some("status") => Subcommand::Status,
        Some("tools") => Subcommand::Tools { openai, openapi },
        Some("call") => {
            let method = positional
                .get(1)
                .cloned()
                .ok_or("usage: tbd_mcp call <tool_or_method> [json_params]")?;
            let params = match positional.get(2) {
                Some(raw) => serde_json::from_str::<Value>(raw)
                    .map_err(|e| format!("invalid JSON parameters: {e}"))?,
                None => json!({}),
            };
            Subcommand::Call { method, params }
        }
        Some("wait-events") => Subcommand::WaitEvents {
            after_seq,
            timeout_ms,
        },
        Some(unknown) => return Err(format!("unknown subcommand '{unknown}' (run --help)")),
    };

    Ok(CliConfig { port, command })
}

fn extract_port_from_url(url: &str) -> Option<u16> {
    let rest = url
        .trim()
        .strip_prefix("http://")
        .or_else(|| url.trim().strip_prefix("https://"))
        .unwrap_or(url.trim());
    let auth = rest.split('/').next()?;
    let (_, port_s) = auth.split_once(':')?;
    port_s.parse::<u16>().ok()
}

fn print_usage() {
    println!(
        "tbd_mcp {} — TBD 3den Tools Universal MCP Server & CLI\n\n\
         USAGE:\n  \
           tbd_mcp [stdio] [--port 19833]                  Run MCP JSON-RPC 2.0 server over stdin/stdout\n  \
           tbd_mcp status [--port 19833]                   Query live Arma 3 3DEN AI Bridge status\n  \
           tbd_mcp tools [--openai | --openapi]            Dump MCP, OpenAI, or OpenAPI 3.1 tool schemas\n  \
           tbd_mcp call <tool_or_method> [json_params]     Invoke any AI Bridge RPC method from CLI\n  \
           tbd_mcp wait-events [--after N] [--timeout-ms]  Long-poll 3DEN 'Ask AI' prompts",
        env!("CARGO_PKG_VERSION")
    );
}

fn run_stdio_mcp_loop<R: BufRead, W: Write>(
    reader: &mut R,
    writer: &mut W,
    port: u16,
) -> io::Result<()> {
    while let Some((frame_mode, raw_json)) = read_next_stdio_frame(reader)? {
        if let Some(resp_val) = process_mcp_message(&raw_json, port) {
            let serialized = serde_json::to_string(&resp_val).unwrap_or_default();
            match frame_mode {
                FramingMode::NewlineJson => {
                    writer.write_all(serialized.as_bytes())?;
                    writer.write_all(b"\n")?;
                    writer.flush()?;
                }
                FramingMode::ContentLength => {
                    let hdr = format!("Content-Length: {}\r\n\r\n", serialized.len());
                    writer.write_all(hdr.as_bytes())?;
                    writer.write_all(serialized.as_bytes())?;
                    writer.flush()?;
                }
            }
        }
    }
    Ok(())
}

fn read_next_stdio_frame<R: BufRead>(reader: &mut R) -> io::Result<Option<(FramingMode, Vec<u8>)>> {
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            return Ok(None);
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        if let Some(rest) = trimmed
            .strip_prefix("Content-Length:")
            .or_else(|| trimmed.strip_prefix("content-length:"))
        {
            let content_len: usize = rest.trim().parse().map_err(|e| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("invalid Content-Length: {e}"),
                )
            })?;
            // Consume remaining header lines up to empty line.
            loop {
                let mut hline = String::new();
                let hn = reader.read_line(&mut hline)?;
                if hn == 0 || hline.trim().is_empty() {
                    break;
                }
            }
            let mut body = vec![0_u8; content_len];
            reader.read_exact(&mut body)?;
            return Ok(Some((FramingMode::ContentLength, body)));
        }

        return Ok(Some((
            FramingMode::NewlineJson,
            trimmed.as_bytes().to_vec(),
        )));
    }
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
                        "tools": { "listChanged": false },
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
            "result": { "tools": build_mcp_tools_json() }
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
                Err(msg) => Some(json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "error": { "code": -32000, "message": msg }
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
            let args = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            let canonical = resolve_tool_or_method(name);
            let timeout_ms = if canonical == "ai_bridge.wait_events" {
                35_000
            } else {
                25_000
            };

            match loopback_rpc(port, &canonical, args, timeout_ms) {
                Ok(env) if env.ok => {
                    let data = env.data.unwrap_or(Value::Null);
                    let text = serde_json::to_string_pretty(&data).unwrap_or_default();
                    Some(json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "content": [{ "type": "text", "text": text }],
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
                        "port": port,
                        "message": format!(
                            "Could not reach Arma 3 (@tbd_3den_tools) on 127.0.0.1:{port} ({conn_err}). Launch Arma 3 with @CBA_A3 + @tbd_3den_tools and open Eden Editor."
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

fn loopback_get_json(port: u16, path: &str, timeout_ms: u64) -> Result<Value, String> {
    let raw = loopback_http_exchange(port, "GET", path, "", timeout_ms)?;
    serde_json::from_str(&raw).map_err(|e| format!("invalid JSON from bridge: {e}"))
}

fn loopback_rpc(
    port: u16,
    method: &str,
    params: Value,
    timeout_ms: u64,
) -> Result<ResponseEnvelope, String> {
    let req_env = RequestEnvelope {
        method: method.to_string(),
        params,
        request_id: None,
    };
    let body = serde_json::to_string(&req_env).map_err(|e| e.to_string())?;
    let raw = loopback_http_exchange(port, "POST", "/rpc", &body, timeout_ms)?;
    serde_json::from_str(&raw).map_err(|e| format!("invalid ResponseEnvelope JSON: {e}"))
}

fn loopback_http_exchange(
    port: u16,
    method: &str,
    path: &str,
    body: &str,
    timeout_ms: u64,
) -> Result<String, String> {
    let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port);
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_millis(1500))
        .map_err(|e| format!("connect 127.0.0.1:{port} failed: {e}"))?;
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
        .map_err(|e| format!("socket write failed: {e}"))?;

    let mut resp_bytes = Vec::new();
    stream
        .read_to_end(&mut resp_bytes)
        .map_err(|e| format!("socket read failed: {e}"))?;
    let text = String::from_utf8_lossy(&resp_bytes);
    let (_, body_part) = text
        .split_once("\r\n\r\n")
        .ok_or_else(|| "malformed HTTP response from bridge".to_string())?;
    Ok(body_part.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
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
        // Port 1 on loopback is closed, exercising clean offline error reporting.
        run_stdio_mcp_loop(&mut reader, &mut output, 1).unwrap();

        let lines: Vec<Value> = String::from_utf8(output)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        // Notification produces no response -> 3 responses for ids 1, 2, 3.
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0]["id"], 1);
        assert_eq!(lines[0]["result"]["serverInfo"]["name"], "tbd-3den-tools");
        assert!(lines[1]["result"]["tools"].as_array().unwrap().len() >= 20);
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
}
