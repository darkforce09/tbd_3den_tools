//! Loopback HTTP/MCP/OpenAPI server and bidirectional SQF <-> Rust RPC bridge.

pub mod coordinator;
pub mod http_server;
pub mod http_wire;
pub mod mcp_rpc;

pub use coordinator::BridgeCoordinator;
pub use http_server::LoopbackServer;
pub use mcp_rpc::handle_mcp_jsonrpc;
