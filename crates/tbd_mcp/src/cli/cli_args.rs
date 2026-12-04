//! CLI argument parser for `tbd_mcp`.

use crate::cli::env_config::{default_bridge_port, extract_port_from_url};
use crate::error::{McpCliError, Result};
use serde_json::{Value, json};

#[derive(Debug, Clone)]
pub(crate) struct CliConfig {
    pub(crate) port: u16,
    pub(crate) command: Subcommand,
}

#[derive(Debug, Clone)]
pub(crate) enum Subcommand {
    StdioMcp,
    Status,
    Instances,
    Tools { openai: bool, openapi: bool },
    Call { method: String, params: Value },
    WaitEvents { after_seq: u64, timeout_ms: u64 },
    Help,
}

/// Parses command-line arguments into a typed [`CliConfig`].
pub(crate) fn parse_cli_args(args: &[String]) -> Result<CliConfig> {
    let mut port = default_bridge_port();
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
                let s = args.get(i).ok_or_else(|| {
                    McpCliError::InvalidArgs("--port requires a port number".into())
                })?;
                port = s
                    .parse()
                    .map_err(|e| McpCliError::InvalidArgs(format!("invalid --port '{s}': {e}")))?;
            }
            "--url" => {
                i += 1;
                let s = args.get(i).ok_or_else(|| {
                    McpCliError::InvalidArgs("--url requires a loopback URL".into())
                })?;
                port = extract_port_from_url(s).ok_or_else(|| {
                    McpCliError::InvalidArgs(format!("could not extract port from URL '{s}'"))
                })?;
            }
            "--openai" => openai = true,
            "--openapi" => openapi = true,
            "--after" => {
                i += 1;
                let s = args.get(i).ok_or_else(|| {
                    McpCliError::InvalidArgs("--after requires a sequence integer".into())
                })?;
                after_seq = s
                    .parse()
                    .map_err(|e| McpCliError::InvalidArgs(format!("invalid --after: {e}")))?;
            }
            "--timeout-ms" => {
                i += 1;
                let s = args.get(i).ok_or_else(|| {
                    McpCliError::InvalidArgs("--timeout-ms requires milliseconds".into())
                })?;
                timeout_ms = s
                    .parse()
                    .map_err(|e| McpCliError::InvalidArgs(format!("invalid --timeout-ms: {e}")))?;
            }
            other => positional.push(other.to_string()),
        }
        i += 1;
    }

    let command = match positional.first().map(String::as_str) {
        None | Some("stdio") | Some("mcp") => Subcommand::StdioMcp,
        Some("status") => Subcommand::Status,
        Some("instances") => Subcommand::Instances,
        Some("tools") => Subcommand::Tools { openai, openapi },
        Some("call") => {
            let method = positional.get(1).cloned().ok_or_else(|| {
                McpCliError::InvalidArgs(
                    "usage: tbd_mcp call <tool_or_method> [json_params]".into(),
                )
            })?;
            let params = match positional.get(2) {
                Some(raw) => serde_json::from_str::<Value>(raw).map_err(|e| {
                    McpCliError::InvalidArgs(format!("invalid JSON parameters: {e}"))
                })?,
                None => json!({}),
            };
            Subcommand::Call { method, params }
        }
        Some("wait-events") => Subcommand::WaitEvents {
            after_seq,
            timeout_ms,
        },
        Some(unknown) => {
            return Err(McpCliError::InvalidArgs(format!(
                "unknown subcommand '{unknown}' (run --help)"
            )));
        }
    };

    Ok(CliConfig { port, command })
}
