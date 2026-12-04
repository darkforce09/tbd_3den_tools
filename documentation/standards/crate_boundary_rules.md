# Crate Boundary & Layout Rules

Every rule below is enforced automatically in CI by `cargo xtask check laws`.

## 1. Crate Tiers & Dependency Firewalls

| Role | Crates | Allowed Workspace Dependencies | Exclusive / Forbidden Third-Party Crates |
|---|---|---|---|
| `contract` | `tbd_protocol` | None | Zero I/O, zero `rusqlite`, zero `tokio`, zero `agent-client-protocol` |
| `storage` | `tbd_storage` | `contract` | **Only** crate allowed to depend on `rusqlite` |
| `domain` | `tbd_terrain`, `tbd_mobility`, `tbd_sweet_markers` | `contract`, `domain` | Zero I/O, zero `rusqlite`, zero `tokio`, zero `agent-client-protocol` |
| `agents` | `tbd_agents` | `contract`, `storage` | **Only** crate allowed to depend on `agent-client-protocol`, `tokio`, `async-channel` |
| `runtime` | `tbd_runtime` | `contract`, `storage`, `domain`, `agents` | Zero `rusqlite`, zero `tokio`, zero `agent-client-protocol` |
| `ffi` | `tbd_extension` | `contract`, `runtime` | **Only** crate permitted `unsafe` (strictly for the 4 Arma 3 `extern "C"` exports) |
| `cli` | `tbd_mcp` | `contract` | Zero `rusqlite`, zero `tokio`, zero `agent-client-protocol` |
| `repo-tool` | `xtask` | None | Zero external crates (`std`-only) |

No workspace crate may depend directly on `anyhow`; all library crates expose structured `thiserror` errors.

## 2. Structural & Naming Laws

1. **Identity:** Every crate under `crates/` has folder name == `[package].name` and declares `[package.metadata.workspace_contract] role = "..."`.
2. **Branch vs. Leaf Folders:** Inside any subdirectory of `src/`, a directory with child directories contains only `mod.rs` (zero loose sibling `.rs` files).
3. **Self-Describing Filenames:** Generic names (`types.rs`, `handler.rs`, `handlers.rs`, `state.rs`, `store.rs`, `utils.rs`, `helpers.rs`, `common.rs`, `misc.rs`) are forbidden.
4. **File Length Caps:** Production `.rs` files are `<= 500` lines; test `.rs` files are `<= 1,000` lines.
5. **Centralized Environment Reads:** Production `std::env::var` / `std::env::var_os` calls are restricted to `crates/tbd_runtime/src/resources/env_config.rs` and `crates/tbd_mcp/src/cli/env_config.rs`.
6. **Documentation:** Every crate and zone (`crates/`, `tools/`) maintains a concise `README.md` (`<= 80` lines); zero `.md` files live inside `src/`.
7. **Test Reachability:** Every `.rs` file under `src/tests/` must be wired into `src/tests/mod.rs`.
