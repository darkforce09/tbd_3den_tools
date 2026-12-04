# TBD 3den Tools

An Arma 3 Eden editor mod (`@tbd_3den_tools`, Arma 3 `2.18+`, requiring `@CBA_A3` `3.18+`) for mission makers of the TBD community. Modular CBA/XEH SQF addons (`addons/main`, `addons/cso`, `addons/library`, `addons/ai_bridge`) convert placed objects into simple objects ("CSO", Custom Simple Objects), maintain a global composition library across missions, and connect live 3DEN terrain/mobility/planning tools to external and ACP-hosted AI agents. Persistence, spatial terrain/physics solving, Sweet Markers compilation, direct ACP agent hosting, and structured IPC/MCP/HTTP run through a 9-crate pure-Rust ECS workspace (`tbd_protocol`, `tbd_storage`, `tbd_terrain`, `tbd_mobility`, `tbd_sweet_markers`, `tbd_agents`, `tbd_runtime`, `tbd_extension`, `tbd_mcp`, plus `tools/xtask`, built as `tbd_3den_tools_x64.dll` and `tbd_mcp` / `tbd_mcp.exe`) that Arma invokes via `RVExtensionArgs` (`callExtension [method, [json]]`) and `RVExtensionRegisterCallback`. HEMTT (`1.24.0`) packs the mod; CI verifies both Linux cross-builds and Windows packages, publishing `@tbd_3den_tools` as an artifact.

---

## 1. Core Project Laws

The project is maintained by AI agents. Keep it small: every rule below states an outcome, and anything that serves no outcome is deleted rather than documented.

1. **No silent deferrals.** Do the whole ask. Never invent "out of scope", "deferred" or ship an MVP and call the task done. Only Sam's explicit words defer a piece; record it in the roadmap checklist. Truly blocked: stop and ask.
2. **Git: direct to `main`.** For parallel work use a worktree: `git worktree add .worktrees/<name> -b <name>`, merge it into `main`, then `git worktree remove .worktrees/<name>` and delete the branch. No other branches. Commit only when asked.
3. **Everything earns its place.** A module, command, check, test, README or document exists only if something uses it: CI, a runbook step, or a reader who needs it. Investigations and probes live in `.workstation/` and are deleted with their task; they never become commands. Delete dead code instead of explaining it. When the clean fix needs a refactor, do the refactor.
4. **Boundaries.** Saved missions must keep loading: `CfgPatches` class `TBD_3den_Tools` (`addons/main/config.cpp`), the Eden attribute classes `CSObject`, `CSO_Align`, `CSO_Super`, `CSO_Local` (`addons/cso/config.cpp`), and inline Game Logic `_soData = [...]` scripts (`addons/cso/functions/fnc_parseLogicData.sqf`) are written into players' `mission.sqm` files and are never renamed. Existing `TBD_DB.db` user libraries automatically and non-destructively copy into `tbd_3den_tools.db` on first load (leaving `TBD_DB.db` untouched as a backup), and every schema version bump (`PRAGMA user_version`) writes a verified `<db>.v<old>.bak` safety copy before migrating. Per-world spatial terrain caches live in `tbd_terrain_cache/<world>.db`, separate from `tbd_3den_tools.db`. The IPC wire contract and AI tool schemas are pinned in `schemas/ipc_protocol.schema.json` and `schemas/ai_tools.schema.json` and enforced by `cargo test`. Native binaries (`tbd_3den_tools_x64.dll`, `tbd_mcp.exe`) sit at the mod root next to `mod.cpp`, never inside a PBO (`.hemtt/project.toml` excludes them from PBOs; the post-build hook copies them and fails the build when missing). Built binaries (`*.dll`, `*.exe`, `tbd_mcp`, `*.pbo`) are never committed; the CI artifact is the distribution.
5. **Names and comments say what things are now.** Self-describing `snake_case` addon, PBO, DLL, DB and Rust crate names; SQF functions sit one per file (`functions/<role>/fnc_<name>.sqf`) compiled via `XEH_PREP.hpp` (`PREP_SUB`) into `tbd_3den_tools_<component>_fnc_<name>` (`FUNC`/`EFUNC` macros), and localization keys follow `STR_tbd_3den_tools_<component>_<Key>`. Comments explain what and why (invariants, constraints, failure modes), never history, ticket ids or retired code. `///` docs are required on all public Rust items (`#![deny(missing_docs)]`). SQF functions keep their standard header block.
6. **Documentation is small and true.** One `README.md`, shipped inside the mod for players and developers: features, usage, build, install; no file-tree listings. Open work lives in a roadmap checklist in the README only while there is open work. When a change alters a menu, attribute, command or build step, update the README in the same commit.
7. **Tests cover core logic only.** UTF-8 chunking math, `RVExtensionArgs` argument unquoting, JSON Schema parity (`schemas/ipc_protocol.schema.json`, `schemas/ai_tools.schema.json`), callback emission, router dispatch, `TBD_DB.db` -> `tbd_3den_tools.db` migration, SQLite CRUD, terrain/mobility/Sweet Markers solvers, and ACP provider/session discovery live as unit tests inside the crates under `crates/tbd_*`. Never pin prose or `Debug`/`Display` output; no property or failpoint suites. Test databases are created under `target/test-runs/`.
8. **CI is the law.** Every rule with a checker runs in CI (`.github/workflows/ci.yml`); a check not in CI is deleted. Gates pin their tools: Rust in `rust-toolchain.toml`, HEMTT (`1.24.0`) by version in the workflow. A gate that cannot run is a bug to fix, never a skip. Before committing: `cargo fmt --all --check`, `cargo xtask check laws`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`, `hemtt check`, and `./build.sh`.
9. **Everything stays in the repository.** Nothing project-related goes to `~`, `~/.cache` or `/tmp`: machine state in the gitignored `.workstation/` (logs in `.workstation/logs/`), worktrees in `.worktrees/`, build and test output in `target/` and `.hemttout/`.

---

## 2. Agent Environment and Workflow

- **Build:** Rust pinned by `rust-toolchain.toml` (with the `x86_64-pc-windows-gnu` target), one `target/`. HEMTT 1.24.0 (`~/.local/bin/hemtt`) packs the mod into `.hemttout/build/` using the CBA compile-time headers in `include/x/cba/`. On Linux `./build.sh` cross-compiles `tbd_3den_tools_x64.dll` with MinGW-w64 and runs `hemtt build`; a native Linux Cargo build produces a `.so` that Arma cannot load. In-game testing needs Arma 3 (`2.18+`) + `@CBA_A3` on Windows or Proton and is Sam's.
- **Machine-local state** (`.workstation/`, gitignored): `logs/`, investigation notes.
- **Tracker:** a roadmap checklist in `README.md` when there is open work; none today.
- **Orchestration is opt-in.** Work in the chat by default; sub-agents only for broad searches or genuinely parallel pieces; multi-agent programs only when Sam asks.
- **Bash discipline.** One build, test or gate per Bash call, each with its own log under `.workstation/logs/`; read logs and large files in ranges.

---

## 3. Repository Map

| Folder | Holds |
|---|---|
| `addons/main/` | Shared CBA/XEH `script_mod.hpp` / `script_macros.hpp` (`PREP_SUB`, `STATE`, `CACHE`, `ROUND_TO`, `RESOLVE_FNC`), `initSettings.inc.sqf`, prefixed `TBD_Rsc*` UI base classes, `CfgPatches` `TBD_3den_Tools` mission shim, `TBD Tools` menu root, exclusive `callExtension` JSON IPC (`ipc/`), keyed event bus (`events/`), once-per-frame system & renderer scheduler (`scheduler/`) |
| `addons/cso/` | Custom Simple Objects attributes (`CSObject`, `CSO_Align`, `CSO_Super`, `CSO_Local`) organized by role (`state`, `queries`, `transforms`, `effects`, `handlers`, `ui`): entity serializer/restorer, Game Logic spawner, clipboard export, help modal |
| `addons/library/` | Global SQLite composition library dialog (`ui/idcs.hpp`, `ui/dialog.hpp`), folder tree, search, and CRUD actions (`effects/`, `ui/`) |
| `addons/ai_bridge/` | Live 3DEN AI Bridge organized by role (`state`, `rpc`, `systems`, `handlers`, `queries`, `transforms`, `effects`, `ui`): data-driven RPC table, registered frame systems & renderers, world/tile/physics/asset scanners, `Alt+Click` viewshed & `Alt+Drag` sightline probes, `AI Focus Zone`, `"Ask AI"` context menu & dialog (`Ctrl+Shift+A`), and `[TBD AI Overlay]` play/save stashing |
| `include/x/cba/` | Official `@CBA_A3` compile-time macro headers resolved by HEMTT's virtual filesystem |
| `crates/tbd_protocol/` | Wire envelopes, UTF-8 chunking, `RVExtensionArgs` unquoting, `schemars` JSON Schema & MCP/OpenAPI/OpenAI tool catalogs, and passive DTOs (`db`, `ai_bridge`, `terrain`, `mobility`, `editor`, `assets`, `vision`, `session`, `agents`) |
| `crates/tbd_storage/` | Exclusive SQLite (`rusqlite`) firewall: `CompositionStore` (`tbd_3den_tools.db` + `TBD_DB.db` migration), `WorldTileCache` (`tbd_terrain_cache/<world>.db`), and `LogFingerprintCache` (`tbd_agent_cache.db`) |
| `crates/tbd_terrain/` | Zero-I/O SoA `TerrainWorld`, safe `.pbo`/`.wrp`/`roads.shp` decoders, 3D LOS, viewshed, overwatch, map digest, and focus-zone geometry |
| `crates/tbd_mobility/` | Zero-I/O Meijster 2D EDT, PhysX kinematics, Lazy Theta\* ground routing, rotary NOE/LZ scanning, race matrix, and clash point planners |
| `crates/tbd_sweet_markers/` | Zero-I/O `swt_markers_a3` briefing & ORBAT compiler (`<= 500` items, RDP simplification, 2D AABB card de-confliction) |
| `crates/tbd_agents/` | Exclusive `agent-client-protocol` / `tokio` / `async-channel` firewall: Strata-style warm ACP hubs (`claude`, `antigravity`, `gemini_cli`, `codex`, `opencode`, `goose`, `qwen`), automatic `tbd_mcp` injection, and computer-wide newest-first session discovery |
| `crates/tbd_runtime/` | Pure-Rust ECS `WorldResources`, static namespace systems, central `env_config`, `EngineCallbackSink`, chunk staging, and loopback HTTP/MCP/OpenAPI/JSON-RPC server (`127.0.0.1:19833`) |
| `crates/tbd_extension/` | Exclusive `unsafe` boundary: thin `cdylib` FFI entry points (`RVExtensionVersion`, `RVExtensionRegisterCallback`, `RVExtension`, `RVExtensionArgs`) compiled to `tbd_3den_tools_x64.dll` |
| `crates/tbd_mcp/` | Standalone zero-dependency `tbd_mcp` / `tbd_mcp.exe` `stdio` MCP proxy and CLI forwarding to the loopback bridge |
| `tools/xtask/` | Zero-dependency architectural law verifier (`cargo xtask check laws\|fmt\|clippy\|test\|all`) for Rust crate boundaries, SQF addon layering, and SQF <-> Rust RPC contract parity |
| `documentation/standards/` | `crate_boundary_rules.md` and `sqf_addon_rules.md`: Rust crate and SQF addon roles, firewalls, layout, and contract rules enforced by `xtask` |
| `schemas/` | `ipc_protocol.schema.json` and `ai_tools.schema.json`, verified against `crates/tbd_protocol` in CI |
| `.hemtt/` | HEMTT project config (`z\tbd_3den_tools`), Steam Workshop publish config (`publish.toml`), and post-build hook staging `tbd_3den_tools_x64.dll` and `tbd_mcp.exe` at the mod root |
| `.github/workflows/` | `ci.yml`: Rust + HEMTT 1.24.0 + `./build.sh` cross-build on Linux, full Windows mod build & `@tbd_3den_tools` artifact upload |
| `build.sh`, `build.bat` | Complete local build scripts for Linux (MinGW-w64 cross-compile + HEMTT) and Windows (MSVC + HEMTT) |
| `.workstation/`, `.worktrees/`, `target/`, `.hemttout/` | Gitignored machine state, linked worktrees, build and test output |

---

## 4. Canonical Commands

```bash
cargo fmt --all --check                                         # Format gate
cargo xtask check laws                                          # Rust crate boundaries, SQF addon layering & RPC contract gate
cargo clippy --workspace --all-targets --locked -- -D warnings  # Lint gate
cargo test --workspace --locked                                 # Protocol, schema, DB migration, solvers, ACP & FFI tests
hemtt check                                                     # SQF, XEH, config and stringtable lints
./build.sh                                                      # Linux: MinGW cross-compiled DLL + complete mod in .hemttout/build/
build.bat                                                       # Windows: MSVC DLL + complete mod in .hemttout/build/
```
