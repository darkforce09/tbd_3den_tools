# `tbd_agents`

- **Role:** `agents` (Strata-style direct ACP client host + machine-wide session discovery)
- **Owns:** Async runtime firewall (`tokio`, `agent-client-protocol`, `async-channel`), warm multiplexed per-provider ACP hubs (`claude`, `antigravity`, `gemini_cli`, `codex`, `opencode`, `goose`, `qwen`), automatic `tbd_mcp` MCP server injection, permission/elicitation handshakes, computer-wide local log discovery (`~/.claude/projects`, `~/.codex/sessions`, `~/.gemini/tmp`), transcript reading, and the synchronous `AgentHostHandle` bridge for `tbd_runtime`.
- **Depends on:** `tbd_protocol`, `tbd_storage`.
- **Forbidden:** Direct Arma FFI, HTTP server loops, `tbd_runtime`.
