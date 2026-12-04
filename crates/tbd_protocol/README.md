# tbd_protocol

**Role:** `protocol` (depends on: none)

Pure passive wire contracts shared across the entire `tbd_3den_tools` workspace:

- `wire/`: Versioned RPC and `ExtensionCallback` envelopes, UTF-8 byte chunking, `RVExtensionArgs` unquoting, and subsystem namespace constants.
- `messages/`: Passive request, response, and domain DTOs grouped by subsystem (`agent_sessions`, `ai_bridge`, `assets`, `composition_library`, `editor`, `mobility`, `session_control`, `terrain`, `vision`).
- `catalog/`: `schemars` JSON Schema bundle generation and universal MCP / OpenAI / OpenAPI 3.1.0 AI tool catalogs.

This crate performs zero filesystem, database, or network I/O and is the only crate allowed to depend directly on `schemars`.
