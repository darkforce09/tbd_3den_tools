//! Loopback-only (`127.0.0.1`) HTTP/1.1 wire framing, server, and MCP JSON-RPC 2.0 adapter.

pub mod http_wire_codec;
pub mod loopback_http_server;
pub mod mcp_jsonrpc_adapter;

pub use http_wire_codec::{HttpRequest, post_loopback_webhook};
pub use loopback_http_server::LoopbackHttpServer;
pub use mcp_jsonrpc_adapter::handle_mcp_jsonrpc;
