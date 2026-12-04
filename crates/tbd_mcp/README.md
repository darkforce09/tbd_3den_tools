# `tbd_mcp`

- **Role:** `cli` (standalone zero-dependency `stdio` MCP proxy and CLI -> `tbd_mcp` / `tbd_mcp.exe`)
- **Owns:** `stdio` JSON-RPC 2.0 MCP server (`NewlineJson` + LSP `Content-Length` framing), CLI subcommands (`stdio`, `status`, `tools`, `call`, `wait-events`), central `env_config` (`TBD_AI_BRIDGE_PORT`, `TBD_AI_BRIDGE_URL`), and raw loopback HTTP forwarding to `127.0.0.1:19833`.
- **Depends on:** `tbd_protocol`.
- **Forbidden:** `unsafe`, `rusqlite`, `tokio`, `agent-client-protocol`, `tbd_runtime`.
