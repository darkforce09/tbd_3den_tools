//! `stdio` MCP JSON-RPC 2.0 framing and request router.

pub(crate) mod mcp_stdio_router;
pub(crate) mod stdio_framing;

pub(crate) use mcp_stdio_router::run_stdio_mcp_loop;
