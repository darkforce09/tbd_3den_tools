# `tbd_runtime`

- **Role:** `runtime` (pure-Rust ECS world resources, static system dispatch, loopback HTTP/MCP server)
- **Owns:** `WorldResources`, static namespace dispatch (`core`, `chunk`, `db`, `ai_bridge`, `terrain`, `mobility`, `editor`, `assets`, `vision`, `session`, `agents`), `RVExtensionArgs` framing and UTF-8 chunk staging, `EngineCallbackSink`, bidirectional SQF RPC coordination, `"Ask AI"` long-polling + loopback webhooks, central `env_config`, and the `127.0.0.1` HTTP/MCP/OpenAPI/JSON-RPC server.
- **Depends on:** `tbd_protocol`, `tbd_storage`, `tbd_terrain`, `tbd_mobility`, `tbd_sweet_markers`, `tbd_agents`.
- **Forbidden:** `unsafe`, `tokio`, `agent-client-protocol`, `rusqlite`.
