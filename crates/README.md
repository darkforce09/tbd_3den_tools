# Workspace Crates

Pure-Rust ECS / data-oriented architecture split into strict single-responsibility crates enforced by `cargo xtask check laws`:

| Crate | Role | Purpose |
|---|---|---|
| [`tbd_protocol`](tbd_protocol/README.md) | `contract` | Wire envelopes, UTF-8 chunking, typed subsystem DTOs, MCP/OpenAPI/OpenAI tool catalog, JSON Schema export |
| [`tbd_storage`](tbd_storage/README.md) | `storage` | Exclusive SQLite (`rusqlite`) firewall: composition library, per-world terrain tile cache, agent log fingerprint cache |
| [`tbd_terrain`](tbd_terrain/README.md) | `domain` | Zero-I/O SoA `TerrainWorld`, safe `.pbo`/`.wrp`/`roads.shp` decoders, 3D LOS, viewshed, overwatch, map digest |
| [`tbd_mobility`](tbd_mobility/README.md) | `domain` | Zero-I/O PhysX kinematics, Meijster 2D EDT, Lazy Theta\* ground routing, rotary NOE/LZ, race matrix, clash points |
| [`tbd_sweet_markers`](tbd_sweet_markers/README.md) | `domain` | Zero-I/O `swt_markers_a3` briefing & ORBAT compiler with RDP simplification and 2D AABB de-confliction |
| [`tbd_agents`](tbd_agents/README.md) | `agents` | Exclusive ACP/Tokio firewall: Strata-style direct ACP client host + computer-wide session discovery |
| [`tbd_runtime`](tbd_runtime/README.md) | `runtime` | ECS `WorldResources`, static namespace systems, SQF RPC coordination, central `env_config`, loopback HTTP/MCP server |
| [`tbd_extension`](tbd_extension/README.md) | `ffi` | Exclusive `unsafe` boundary: thin Arma 3 `callExtension` C ABI `cdylib` (`tbd_3den_tools_x64.dll`) |
| [`tbd_mcp`](tbd_mcp/README.md) | `cli` | Standalone zero-dependency `stdio` MCP proxy & CLI (`tbd_mcp` / `tbd_mcp.exe`) |

See [crate_boundary_rules.md](../documentation/standards/crate_boundary_rules.md) for tier rules and firewalls.
