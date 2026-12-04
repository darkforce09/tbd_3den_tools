//! `stdio` MCP JSON-RPC 2.0 framing and request router.

pub(crate) mod mcp_stdio_router;
pub(crate) mod stdio_framing;
pub(crate) mod tools_changed_watcher;

pub(crate) use mcp_stdio_router::run_stdio_mcp_loop;
pub(crate) use tools_changed_watcher::SharedOutput;
