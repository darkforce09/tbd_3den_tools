//! Executes parsed `tbd_mcp` CLI subcommands (`stdio`, `status`, `tools`, `call`, `wait-events`, `help`).

use crate::cli::cli_args::{CliConfig, Subcommand};
use crate::client::{
    discover_loopback_instances, fetch_tool_catalog, loopback_get_json, loopback_rpc,
};
use crate::stdio::{SharedOutput, run_stdio_mcp_loop};
use serde_json::json;
use std::io::{self, BufReader, Write};
use std::sync::{Arc, Mutex};
use tbd_protocol::messages::ai_bridge::DEFAULT_INSTANCE_PORT_SPAN;
use tbd_protocol::{
    build_mcp_tools_json, build_openai_tools_json, build_openapi_spec_json, resolve_tool_or_method,
};

/// Executes `cfg`, returning `Err(exit_code)` on non-zero failure.
pub(crate) fn run_subcommand(cfg: CliConfig) -> Result<(), i32> {
    match cfg.command {
        Subcommand::StdioMcp => {
            let stdin = io::stdin();
            let mut reader = BufReader::new(stdin.lock());
            let output = Arc::new(Mutex::new(SharedOutput {
                writer: io::stdout(),
                framing: None,
            }));
            if let Err(e) = run_stdio_mcp_loop(&mut reader, &output, cfg.port, true) {
                eprintln!("[tbd_mcp] fatal stdio error: {e}");
                return Err(1);
            }
            Ok(())
        }
        Subcommand::Status => match loopback_get_json(cfg.port, "/status", 3000) {
            Ok(val) => {
                let _ = writeln!(
                    io::stdout().lock(),
                    "{}",
                    serde_json::to_string_pretty(&val).unwrap_or_default()
                );
                Ok(())
            }
            Err(err) => {
                let out = json!({
                    "ok": false,
                    "bridge_reachable": false,
                    "port": cfg.port,
                    "message": err.to_string()
                });
                let _ = writeln!(
                    io::stdout().lock(),
                    "{}",
                    serde_json::to_string_pretty(&out).unwrap_or_default()
                );
                Err(1)
            }
        },
        Subcommand::Instances => {
            let resp = discover_loopback_instances(cfg.port, DEFAULT_INSTANCE_PORT_SPAN);
            let _ = writeln!(
                io::stdout().lock(),
                "{}",
                serde_json::to_string_pretty(&resp).unwrap_or_default()
            );
            Ok(())
        }
        Subcommand::Tools { openai, openapi } => {
            let catalog = fetch_tool_catalog(cfg.port);
            let doc = if openapi {
                build_openapi_spec_json(&catalog, cfg.port)
            } else if openai {
                build_openai_tools_json(&catalog)
            } else {
                json!({ "tools": build_mcp_tools_json(&catalog) })
            };
            let _ = writeln!(
                io::stdout().lock(),
                "{}",
                serde_json::to_string_pretty(&doc).unwrap_or_default()
            );
            Ok(())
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
                    if env.ok { Ok(()) } else { Err(1) }
                }
                Err(err) => {
                    eprintln!("error: {err}");
                    Err(1)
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
                    Ok(())
                }
                Err(err) => {
                    eprintln!("error: {err}");
                    Err(1)
                }
            }
        }
        Subcommand::Help => {
            print_usage();
            Ok(())
        }
    }
}

fn print_usage() {
    println!(
        "tbd_mcp {} — TBD 3den Tools Universal MCP Server & CLI\n\n\
         USAGE:\n  \
           tbd_mcp [stdio] [--port 19833]                  Run MCP JSON-RPC 2.0 server over stdin/stdout\n  \
           tbd_mcp status [--port 19833]                   Query live Arma 3 AI Bridge status\n  \
           tbd_mcp instances [--port 19833]                Discover all running Arma 3 bridge instances (19833..19848)\n  \
           tbd_mcp tools [--openai | --openapi]            Dump MCP, OpenAI, or OpenAPI 3.1 tool schemas\n  \
           tbd_mcp call <tool_or_method> [json_params]     Invoke any AI Bridge RPC method from CLI\n  \
           tbd_mcp wait-events [--after N] [--timeout-ms]  Long-poll 3DEN 'Ask AI' prompts",
        env!("CARGO_PKG_VERSION")
    );
}
