//! Unit tests for automatic `tbd_3den_tools` MCP server injection into ACP sessions.

use crate::acp::mcp_auto_wire::{build_tbd_mcp_servers, names_tbd_mcp_server};
use std::path::Path;

#[test]
fn injects_tbd_mcp_unless_already_configured_in_mcp_json() {
    let exe = Path::new("/opt/tbd/tbd_mcp");
    let auto = build_tbd_mcp_servers(Some(exe), None, true);
    assert_eq!(auto.len(), 1);

    let disabled = build_tbd_mcp_servers(Some(exe), None, false);
    assert!(disabled.is_empty());

    let project_json = r#"{"mcpServers":{"tbd_3den_tools":{"command":"/custom/tbd_mcp"}}}"#;
    assert!(names_tbd_mcp_server(project_json));
    let skipped = build_tbd_mcp_servers(Some(exe), Some(project_json), true);
    assert!(skipped.is_empty());

    let other_json = r#"{"mcpServers":{"other":{"command":"foo"}}}"#;
    assert!(!names_tbd_mcp_server(other_json));
    let kept = build_tbd_mcp_servers(Some(exe), Some(other_json), true);
    assert_eq!(kept.len(), 1);
}
