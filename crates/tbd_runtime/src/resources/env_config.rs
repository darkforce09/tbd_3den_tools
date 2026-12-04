//! Centralized environment variable reader for `tbd_runtime`.
//!
//! All `std::env::var` / `std::env::var_os` lookups inside the workspace library crates
//! live exclusively in this module (enforced by `cargo xtask check laws`).

use std::path::{Path, PathBuf};
use tbd_agents::{AgentProviderKey, LaunchEnvironment};

/// Builds a [`LaunchEnvironment`] for `tbd_agents` from process environment variables
/// and the runtime's `root_dir`.
pub fn load_agent_launch_env(root_dir: &Path) -> LaunchEnvironment {
    let path = std::env::var_os("PATH");
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from);
    let tbd_mcp_exe = resolve_tbd_mcp_exe(root_dir);

    let mut command_overrides = Vec::new();
    for provider in AgentProviderKey::ALL {
        let env_key = format!("TBD_AGENT_CMD_{}", provider.as_str().to_ascii_uppercase());
        if let Ok(cmd) = std::env::var(&env_key)
            && !cmd.trim().is_empty()
        {
            command_overrides.push((provider, cmd));
        }
    }

    let workspace_root = std::env::current_dir().unwrap_or_else(|_| root_dir.to_path_buf());

    LaunchEnvironment {
        path,
        home,
        tbd_mcp_exe,
        workspace_root,
        command_overrides,
    }
}

fn resolve_tbd_mcp_exe(root_dir: &Path) -> Option<PathBuf> {
    if let Some(explicit) = std::env::var_os("TBD_MCP_EXE") {
        let p = PathBuf::from(explicit);
        if p.is_file() {
            return Some(p);
        }
    }
    let bin_name = if cfg!(windows) {
        "tbd_mcp.exe"
    } else {
        "tbd_mcp"
    };
    let next_to_root = root_dir.join(bin_name);
    if next_to_root.is_file() {
        return Some(next_to_root);
    }
    if let Ok(cur_exe) = std::env::current_exe()
        && let Some(parent) = cur_exe.parent()
    {
        let sibling = parent.join(bin_name);
        if sibling.is_file() {
            return Some(sibling);
        }
    }
    None
}
