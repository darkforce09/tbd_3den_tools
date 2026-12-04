//! Installed ACP provider discovery, `PATH` resolution, and cached `claude-agent-acp` fast path.

use crate::error::{AgentError, Result};
use crate::state::{AgentProviderKey, ProviderHubStatus};
use agent_client_protocol::{AcpAgent, AcpAgentConfig};
use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use tbd_protocol::messages::agent_sessions::AgentProviderInfoDto;

/// Environment values injected by the host runtime (avoids scattered `std::env::var` reads).
#[derive(Debug, Clone, Default)]
pub struct LaunchEnvironment {
    /// Executable search path (`PATH`).
    pub path: Option<OsString>,
    /// User home directory (`HOME` / `USERPROFILE`) for cached adapter & local log discovery.
    pub home: Option<PathBuf>,
    /// Path to `tbd_mcp` / `tbd_mcp.exe` for automatic MCP server injection into ACP sessions.
    pub tbd_mcp_exe: Option<PathBuf>,
    /// Default workspace / mission directory (`cwd`) for new sessions and `scope = "workspace"`.
    pub workspace_root: PathBuf,
    /// Optional per-provider launch command overrides.
    pub command_overrides: Vec<(AgentProviderKey, String)>,
}

/// Returns the configured command line for `provider`: explicit override or default.
pub fn command_line(
    provider: AgentProviderKey,
    overrides: &[(AgentProviderKey, String)],
) -> String {
    overrides
        .iter()
        .find(|(p, cmd)| *p == provider && !cmd.trim().is_empty())
        .map_or_else(
            || provider.default_command().to_string(),
            |(_, cmd)| cmd.clone(),
        )
}

/// Resolves the fastest launch command for `provider`: uses a local or `~/.npm/_npx` cached
/// `claude-agent-acp` binary when present to bypass multi-second `npx` startup overhead.
pub fn resolved_launch_command(provider: AgentProviderKey, env: &LaunchEnvironment) -> String {
    let overridden = env
        .command_overrides
        .iter()
        .any(|(p, cmd)| *p == provider && !cmd.trim().is_empty());
    let default_cmd = command_line(provider, &env.command_overrides);
    if overridden || provider != AgentProviderKey::Claude {
        return default_cmd;
    }
    if let Some(search) = env.path.as_deref()
        && let Some(bin) = find_program(Path::new("claude-agent-acp"), search)
    {
        return bin.display().to_string();
    }
    if let Some(home) = env.home.as_deref()
        && let Some(cached) = find_cached_claude_acp(home)
    {
        return cached.display().to_string();
    }
    default_cmd
}

/// Parses a shell-style launch command into an [`AcpAgentConfig`].
pub fn parse_command(command: &str) -> Result<AcpAgentConfig> {
    AcpAgent::from_str(command)
        .map(AcpAgent::into_config)
        .map_err(|e| {
            AgentError::ProviderUnavailable(format!("cannot parse command \"{command}\": {e}"))
        })
}

/// Constructs a launchable [`AcpAgent`] transport from `command`.
pub fn launch_agent(command: &str) -> Result<AcpAgent> {
    let config = parse_command(command)?;
    Ok(AcpAgent::new(config))
}

/// Locates `program` on disk or on `search_path` (checking `.exe`/`.cmd`/`.bat` on Windows).
pub fn find_program(program: &Path, search_path: &OsStr) -> Option<PathBuf> {
    if program.components().count() > 1 {
        return program.is_file().then(|| program.to_path_buf());
    }
    let names: Vec<PathBuf> = if cfg!(windows) && program.extension().is_none() {
        ["exe", "cmd", "bat"]
            .iter()
            .map(|ext| program.with_extension(ext))
            .collect()
    } else {
        vec![program.to_path_buf()]
    };
    std::env::split_paths(search_path)
        .flat_map(|dir| names.iter().map(move |name| dir.join(name)))
        .find(|candidate| candidate.is_file())
}

/// Scans all supported ACP providers against `env` and merges live hub connection state.
pub fn discover_providers(
    env: &LaunchEnvironment,
    hub_statuses: &HashMap<AgentProviderKey, ProviderHubStatus>,
) -> Vec<AgentProviderInfoDto> {
    AgentProviderKey::ALL
        .into_iter()
        .map(|provider| {
            let command = resolved_launch_command(provider, env);
            let missing_reason = match parse_command(&command) {
                Err(err) => Some(err.to_string()),
                Ok(config) => env.path.as_deref().and_then(|search| {
                    find_program(config.command(), search).is_none().then(|| {
                        format!(
                            "{} is not installed. {}",
                            config.command().display(),
                            provider.install_hint()
                        )
                    })
                }),
            };
            let status = hub_statuses.get(&provider);
            AgentProviderInfoDto {
                key: provider.as_str().to_string(),
                name: provider.display_name().to_string(),
                command,
                installed: missing_reason.is_none(),
                missing_reason,
                connected: status.is_some_and(|s| s.connected),
                capabilities: status.map(|s| s.capabilities.clone()).unwrap_or_default(),
            }
        })
        .collect()
}

fn find_cached_claude_acp(home: &Path) -> Option<PathBuf> {
    let npx_dir = home.join(".npm").join("_npx");
    let entries = std::fs::read_dir(npx_dir).ok()?;
    let bin_name = if cfg!(windows) {
        "claude-agent-acp.cmd"
    } else {
        "claude-agent-acp"
    };
    for entry in entries.flatten() {
        let dir = entry.path();
        let pkg = dir
            .join("node_modules")
            .join("@agentclientprotocol")
            .join("claude-agent-acp")
            .join("package.json");
        let bin = dir.join("node_modules").join(".bin").join(bin_name);
        if bin.is_file()
            && std::fs::read_to_string(&pkg)
                .ok()
                .is_some_and(|text| text.contains("\"0.113.0\""))
        {
            return Some(bin);
        }
    }
    None
}
