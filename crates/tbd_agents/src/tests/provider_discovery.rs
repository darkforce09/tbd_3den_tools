//! Unit tests for ACP provider discovery and cached `claude-agent-acp` fast path.

use crate::acp::provider_discovery::{
    LaunchEnvironment, discover_providers, resolved_launch_command,
};
use crate::state::AgentProviderKey;
use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;

fn test_dir(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/test-runs/tbd_agents")
        .join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn discovers_all_seven_providers_and_detects_missing_binaries() {
    let empty_bin = test_dir("empty_path");
    let env = LaunchEnvironment {
        path: Some(OsString::from(empty_bin.as_os_str())),
        home: Some(empty_bin.clone()),
        tbd_mcp_exe: None,
        workspace_root: empty_bin,
        command_overrides: Vec::new(),
    };

    let list = discover_providers(&env, &HashMap::new());
    assert_eq!(list.len(), AgentProviderKey::ALL.len());
    assert!(
        list.iter()
            .all(|p| !p.installed && p.missing_reason.is_some())
    );
}

#[test]
fn cached_claude_acp_fast_path_replaces_npx_command() {
    let root = test_dir("claude_fast_path");
    let npx_pkg = root
        .join(".npm")
        .join("_npx")
        .join("abc123")
        .join("node_modules")
        .join("@agentclientprotocol")
        .join("claude-agent-acp");
    let npx_bin_dir = root
        .join(".npm")
        .join("_npx")
        .join("abc123")
        .join("node_modules")
        .join(".bin");
    fs::create_dir_all(&npx_pkg).unwrap();
    fs::create_dir_all(&npx_bin_dir).unwrap();
    fs::write(npx_pkg.join("package.json"), r#"{"version":"0.113.0"}"#).unwrap();
    let bin_name = if cfg!(windows) {
        "claude-agent-acp.cmd"
    } else {
        "claude-agent-acp"
    };
    let bin_path = npx_bin_dir.join(bin_name);
    fs::write(&bin_path, "#!/bin/sh\n").unwrap();

    let env = LaunchEnvironment {
        path: Some(OsString::from(root.as_os_str())),
        home: Some(root.clone()),
        tbd_mcp_exe: None,
        workspace_root: root,
        command_overrides: Vec::new(),
    };
    let resolved = resolved_launch_command(AgentProviderKey::Claude, &env);
    assert_eq!(resolved, bin_path.display().to_string());
}
