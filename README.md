# TBD 3den Tools

Eden Editor suite for mission optimization, cross-mission composition management, and live AI tactical planning in Arma 3 (`2.18+`, requires `@CBA_A3` `3.18+`).

## Features

### Custom Simple Objects (CSO)
Converts placed Eden objects into Simple Objects to improve mission frame rates while keeping missions editable.
*   **Mass Conversion**: Handles thousands of placed objects in a single pass.
*   **Attributes**:
    *   **Align to Terrain**: Tilts simple objects to match terrain slope.
    *   **Force Super Simple**: Removes physics (visual-only) for maximum frame rate; keeps basic collision when unchecked.
    *   **Create Locally**: Spawns objects client-side for zero network overhead, or globally when unchecked.
*   **Non-Destructive**: Compacted Game Logic entities restore back into editable Eden objects with layers and textures intact. Existing saved missions (`mission.sqm`) remain 100% compatible.

### Global Composition Library
Persistent library for saving and organizing compositions across missions.
*   **SQLite Storage**: Backed by the `tbd_3den_tools_x64.dll` Rust extension (`tbd_3den_tools.db`).
*   **Automatic Database Upgrade**: Existing `TBD_DB.db` composition libraries are automatically copied and migrated to `tbd_3den_tools.db` on first load while keeping `TBD_DB.db` untouched on disk as a backup.
*   **Exact Positioning & Organization**: Preserves world-space coordinates, folders, inline renaming, and live search.

### AI Bridge & Tactical Planning Suite
Zero-Python, map-agnostic, modset-agnostic tactical planning engine hosted directly inside `tbd_3den_tools_x64.dll` (`127.0.0.1:19833` by default, configurable in **Addon Options > TBD 3den Tools > AI Bridge**) plus the standalone `tbd_mcp` / `tbd_mcp.exe` MCP CLI.
*   **Universal Agent Connectivity & Direct ACP Hosting**:
    *   **MCP (`stdio` & Streamable HTTP)**: Connect via `tbd_mcp` / `tbd_mcp.exe` (`stdio`) or directly to `http://127.0.0.1:19833/mcp` from Claude Code, Claude Desktop, Gemini/Antigravity, Cursor, Windsurf, Cline, or OpenCode.
    *   **Direct ACP Client & Computer-Wide Session Discovery (`agents.*`)**: Discover installed ACP providers (`claude`, `antigravity`, `gemini_cli`, `codex`, `opencode`, `goose`, `qwen`), browse existing sessions across the computer sorted newest first (`agents.list_sessions`, `agents.get_session_transcript`), start/resume/fork interactive ACP sessions with `tbd_mcp` auto-wired (`agents.start_session`, `agents.resume_session`, `agents.send_prompt`), and stream live events over `agents.poll_events` or `GET /agents/events/wait`.
    *   **Local LLMs & Generic Tool-Calling**: Auto-generated OpenAPI 3.1 (`GET /openapi.json`), OpenAI function-calling schemas (`GET /tools/openai.json`), JSON-RPC (`POST /rpc`, `POST /rpc/<tool>`), and `"Ask AI"` long-polling (`GET /events/wait`) for Ollama, LM Studio, OpenWebUI, and `llama.cpp`.
*   **Hybrid Terrain, 3D LOS & Physics Mobility**:
    *   Streams and caches `512m x 512m` terrain, surface friction (`CfgSurfaces`), road/bridge (`getRoadInfo`), and 3D obstacle/building (`buildingPos`) tiles per world (`tbd_terrain_cache/<world>.db`) on any map (including encrypted `.ebo` maps), with optional `.wrp` / `.pbo` `OPRW` import (`terrain.import_wrp`).
    *   3D sightline raycasting (`terrain.check_los`), 8-sector viewsheds (`terrain.viewshed`), hull-down reverse-slope overwatch ranking (`terrain.find_overwatch`), and whole-map digests (`terrain.map_digest`).
    *   Dynamic `CfgVehicles` Newtonian/PhysX mobility solver (`mobility.solve_route` in `terrain`, `offroad`, `tactical`, and `road` modes via Meijster 2D EDT + Anisotropic Lazy Theta\*), helicopter NOE routing & rotor-clear LZ finder (`mobility.find_lzs`), objective race matrices (`mobility.race_matrix`), and equal-time meeting-engagement clash points (`mobility.clash_points`).
*   **Non-Destructive Overlays & Sweet Markers (`swt_markers_a3`) Compiler**:
    *   Projects markers, comments, and `POLYLINE` routes onto `[TBD AI Overlay]` inside `collect3DENHistory` (`Ctrl+Z` safe), automatically stashing and stripping temporary AI overlays before scenario preview or mission save so they never bake into exported `.pbo` missions.
    *   Compiles Ramer-Douglas-Peucker simplified routes, 2D collision-free tactical cards, and ORBAT sidebars (`<= 500` items, `;`-sanitized) straight to `copyToClipboard` (`editor.export_swt`).
*   **Live Game, Multi-Instance & Playtesting Automation**:
    *   Stays active across Main Menu, Eden Editor, Host Settings, MP Role Assignment Lobby, Briefing, and Live Missions, with automatic loopback port fallback (`19833..=19848`) so multiple Arma 3 instances (e.g. hosted MP server + client) run simultaneously.
    *   Discover instances via `session_list_instances` or `tbd_mcp instances`, route any MCP tool call to a specific instance with `target_port` (or `--port`), evaluate `local`/`server`/`global` SQF (`session_eval_sqf`, controlled by the **Allow SQF Evaluation over Loopback Bridge** CBA setting), deterministically inspect/slot/continue the MP lobby (`lobby_get_state`, `lobby_select_slot`, `lobby_continue`), inspect/drive UI displays (`ui_list_displays`, `ui_inspect_display`, `ui_interact`, plus `session_control` `start_mp_preview` / `end_mission`), capture live window screenshots (`vision_screenshot`), and tail/filter per-instance `.rpt` logs with script-error detection (`session_read_rpt`).
*   **Deterministic Screens, Menus & Settings (no screenshots or pixel clicks)**: every tool reflects the live display or merged config, so modded entries appear automatically.
    *   **3DEN menu bar & asset browser**: read every menu, submenu, and toolbar button with class name and enabled/checked state, and invoke one by class name, path, or IDC (`editor_list_menu`, `editor_invoke_menu`); read and page/search the right-panel asset trees across all mods and switch edit mode and submode (`editor_get_asset_browser`, `editor_set_asset_mode`). `editor_apply_ops` places and moves entities with full `[pitch, bank, yaw]` rotation and terrain/object snapping through the 3DEN `position`/`rotation` attributes (one `Ctrl+Z` step).
    *   **`Cfg3DEN` attributes**: list every mission section (Scenario, Environment/Intel, Multiplayer, Performance, Preferences, modded) and entity/module attribute with property key, label, control kind, options, range, and current value (`attributes_list`, `attributes_get`), set them validated and verified in one undo step (`attributes_set`), or drive the live attributes dialog for scripted mod controls (`attributes_dialog`).
    *   **Menus**: read the main menu, server browser (tabs, server rows, details), pause menu, and connect dialogs, press any button by class name or IDC (`menu_get_state`, `menu_activate`), and switch tab, select, join, or direct-connect with a password (`menu_server_browser`).
    *   **Settings**: read video, audio, game, key-binding, and CBA Addon Options settings with values, options, and ranges, and change them through the real options dialogs or the CBA settings API with validation and read-back (`settings_list_categories`, `settings_get`, `settings_set`). Key bindings are read-only: Arma's key-capture dialog only accepts physical keyboard input. CBA settings exist only once the 3DEN editor or a mission is loaded.

### Development Utilities
*   **Clipboard Export**: Exports standalone SQF spawn scripts or raw object arrays to the clipboard.
*   **Game Logic Spawner**: Compacts marked objects into a self-contained Game Logic entity that spawns Simple Objects at mission start without requiring the mod on servers or clients.

## Usage

### Optimization
1.  Select objects in Eden.
2.  Enable **"Create as simple object?"** in Object Attributes (**State Special**).
3.  Open **TBD Tools > CSO Operations** in the Eden menu bar.

### Global Library
1.  Open **TBD Tools > TBD Global Library (Saved Groups)** (or right-click selected entities and choose **Save to Library**).
2.  **Save**: Select entities in Eden, enter a composition name, and click **SAVE**.
3.  **Load**: Select a saved composition in the tree and click **LOAD**.

### AI Bridge & Interactive 3DEN Tools
1.  **Interactive Probes (2D Map & 3D View)**:
    *   `Alt + Left-Click`: Drop a 360-degree observer viewshed pin (`active_viewshed_probe` in `editor.get_context`).
    *   `Alt + Left-Drag`: Measure a live 3D sightline across terrain, foliage, and buildings (`active_los_probe` in `editor.get_context`).
    *   `Alt + Shift + Left-Drag`: Draw and set the active **AI Focus Zone** (`editor.inspect_zone`).
2.  **Ask AI**: Right-click anywhere in 3DEN and open **Ask AI**, press `Ctrl+Shift+A`, or use **TBD Tools > AI Bridge & Tactical Planner** to queue a contextual prompt with cursor coordinates, slope, surface, hovered entity, and 50m cover telemetry.
3.  **Connect an MCP Client**: Point your MCP client at `http://127.0.0.1:19833/mcp` (Streamable HTTP) or run `tbd_mcp.exe` (Windows) / `./tbd_mcp` (Linux/Proton) as a `stdio` MCP server (`--port 19833`).

## External Mod Tool SDK

Other mods can add their own AI tools without depending on `@tbd_3den_tools`. When `@tbd_3den_tools` is loaded, every tool shows up as `ext_<name>` in MCP `tools/list` (both `/mcp` and `tbd_mcp`, so ACP agents see it too), `GET /tools/openai.json`, `GET /openapi.json`, and `POST /rpc/ext_<name>`. MCP clients receive `notifications/tools/list_changed` when the set changes. Without `@tbd_3den_tools` the declarations below are inert. Do **not** add `tbd_3den_tools_*` to `requiredAddons`.

**Declare in config** (always present, from the main menu on):

```cpp
class CfgTBDTools {
    class mymod_spawn_ied {                                   // tool name: ^[a-z0-9_]{1,48}$ -> ext_mymod_spawn_ied
        description = "Spawn an IED at a world position";
        function = "mymod_fnc_spawnIed";                      // global code variable, called as [_args]
        inputSchemaFile = "\mymod\addons\ied\spawn_ied.json"; // or inputSchema = "{""type"":""object"",...}"
        timeout = 10;                                         // optional, seconds, 1..25
    };
};
```

**Register at runtime** (lives until the next mission or 3DEN load), from the mod's XEH `postInit` or later. `CBA_fnc_localEvent` does nothing when `@tbd_3den_tools` is absent:

```sqf
["tbd_3den_tools_registerTool", [
    "mymod_spawn_ied",                 // name
    "Spawn an IED at a world position", // description
    _schema,                           // JSON string or HashMap; "" = no arguments
    "mymod_fnc_spawnIed",              // function name or {code}
    10                                 // optional timeout in seconds
]] call CBA_fnc_localEvent;
["tbd_3den_tools_unregisterTool", ["mymod_spawn_ied"]] call CBA_fnc_localEvent;
```

**Handler contract:**
- It is called as `[_args] call _handler`, where `_args` is a HashMap of the AI client's arguments.
- It runs unscheduled on the main thread, so `sleep` and `waitUntil` are not allowed.
- It returns any JSON-serializable value; `nil` becomes `{}`. `throw "reason"` returns a tool error.
- If a handler crashes with a script error or runs past its `timeout`, the call fails and the bridge keeps working.

**Rules:**
- The schema must be a JSON object with `"type": "object"`.
- The name is lowercased. When two mods register the same name, the last one wins and the RPT logs a warning.
- Invalid tools are skipped and logged to the RPT as `[TBD 3den Tools] External tool '<name>' ... rejected`.

## Building from Source

Modular CBA/XEH SQF addons live under `addons/` (`main`, `cso`, `library`, `ai_bridge`), CBA compile-time macro headers in `include/x/cba/`, the modular Rust ECS workspace in `crates/` (`tbd_protocol`, `tbd_storage`, `tbd_terrain`, `tbd_mobility`, `tbd_sweet_markers`, `tbd_agents`, `tbd_runtime`, `tbd_extension`, `tbd_mcp`) with verifier `tools/xtask`, committed JSON Schemas in `schemas/` (`ipc_protocol.schema.json`, `ai_tools.schema.json`), and HEMTT packaging in `.hemtt/`. The Rust toolchain is pinned in `rust-toolchain.toml` and installed automatically by `rustup`.

### Complete Windows Build

Install [Rust](https://rustup.rs/) with the 64-bit Windows MSVC toolchain and Visual Studio C++ Build Tools, plus [HEMTT](https://hemtt.dev/) (**1.24.0**) on `PATH`. From the repository root:

```bat
build.bat
```

The script compiles `tbd_3den_tools_x64.dll` and `tbd_mcp.exe`, stages them at the repository root, and runs `hemtt build`.

### Linux Cross-Compilation

Install Rust, HEMTT (**1.24.0**), and a MinGW-w64 C toolchain providing `x86_64-w64-mingw32-gcc` and `x86_64-w64-mingw32-ar` on `PATH`. From the repository root:

```sh
./build.sh
```

A native Linux Cargo build produces a Linux `.so` rather than the Windows DLL required by Arma 3; `./build.sh` cross-compiles `tbd_3den_tools_x64.dll` and `tbd_mcp.exe` for `x86_64-pc-windows-gnu`, builds the native Linux `./tbd_mcp` binary for Proton host agents, and runs `hemtt build`.

### Build Output

Both `build.bat` and `./build.sh` write the complete local mod to **`.hemttout/build/`**: `tbd_3den_tools_main.pbo`, `tbd_3den_tools_cso.pbo`, `tbd_3den_tools_library.pbo`, and `tbd_3den_tools_ai_bridge.pbo` inside `addons/`, with `tbd_3den_tools_x64.dll`, `tbd_mcp.exe`, `mod.cpp`, `README.md`, `LICENSE.md`, and `AUTHORS.txt` at the mod root. Direct `hemtt build` requires `tbd_3den_tools_x64.dll` and `tbd_mcp.exe` already staged at the repository root; the post-build hook fails the build if either is missing.

### Checks and CI

Run all verification gates from the repository root:

```sh
cargo fmt --all --check
cargo xtask check laws
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
hemtt check
```

If you modify IPC protocol or AI tool types in `crates/tbd_protocol`, regenerate the committed JSON Schemas with:

```sh
UPDATE_SCHEMA=1 cargo test -p tbd_protocol --locked
```

The CI workflow (`.github/workflows/ci.yml`) runs Rust formatting, `cargo xtask check laws` (Rust crate boundaries, SQF addon layering, and SQF <-> Rust RPC contract parity), Clippy, unit/migration/schema/mobility/bridge tests, `hemtt check` (`1.24.0`), and `./build.sh` on Linux, and builds and uploads the `@tbd_3den_tools` Windows mod artifact (`tbd_3den_tools`) on Windows.

### Steam Workshop Publishing

Workshop metadata is configured in `.hemtt/publish.toml`, with the Workshop description in `DESCRIPTION.md`, release notes in `CHANGELOG.md` (matching the version in `.hemtt/project.toml`), and the Workshop item ID in `meta.cpp`.

Build and stage the Windows binaries first (`./build.sh` or `build.bat`), then preview or publish with HEMTT (`1.24.0`):

```sh
hemtt publish --dry-run    # Validate metadata, description, changelog, and release build without uploading
hemtt publish              # Build a signed release and upload to Steam Workshop (requires Steam running)
```

## Installation

1.  Subscribe to and enable **`@CBA_A3`** in the Arma 3 Launcher.
2.  Download and extract the CI workflow's `tbd_3den_tools` artifact, or copy `.hemttout/build/` into a local `@tbd_3den_tools` folder.
3.  Add `@tbd_3den_tools` to the Arma 3 Launcher as a local mod and enable it alongside `@CBA_A3`. Keep `tbd_3den_tools_x64.dll` and `tbd_mcp.exe` at the mod root alongside `mod.cpp` and `addons/`. If Windows blocks the binaries, right-click them, open **Properties**, and check **Unblock**.

## Roadmap

Deterministic, mod-agnostic 3DEN & Arma 3 agent interaction (reflecting live `configFile` / `Cfg3DEN` / UI state as structured JSON without hardcoding vanilla-only items or requiring screenshots to read UI state):

- [x] **Dynamic 3DEN Menu Bar & Toolbar Reflection**: Discover and invoke any vanilla or modded entry in `Display3DEN` (`MenuStrip`, submenus such as `Attributes > General / Environment / Multiplayer / Performance / <Modded>`, and top toolbar actions) dynamically from merged config and live controls.
- [x] **Mod-Agnostic Asset Browser & Robust Placement/Rotation**: Reflect the live right-sidebar Asset Browser (edit modes, side submodes, and modded units/modules/props/markers trees) and provide deterministic, `Ctrl+Z`-safe placement, icon/tree refresh, terrain-snap, and 3D rotation helpers that avoid vanilla `create3DENEntity` / rotation quirks.
- [x] **Structured `Cfg3DEN` Attribute Inspection & Editing**: Enumerate mission-level and entity/group/module/trigger/marker attribute categories (vanilla and modded) with labels, control types, allowed values, and current checked/selected states via `Cfg3DEN` + `get3DENMissionAttribute`/`set3DENMissionAttribute`/`get3DENAttribute`/`set3DENAttribute`, with a live `Display3DENEditAttributes` (`IDD 315`) fallback for custom scripted mod controls.
- [x] **Per-Screen Deterministic Subsystems & Standardization**: Add dedicated `WorldResources` subsystems for Arma 3's remaining core screens (Main Menu, Server Browser, Pause/Interrupt, Video/Audio/Game/Controls settings, and CBA Addon Options) alongside `lobby.*` and `editor.*`, then standardize shared state/action schemas across all screen subsystems.
- [ ] **Character Control & Automated QA (`player.*`)**: Control the live player unit (movement/walk-into-geometry probing, stance `STAND`/`CROUCH`/`PRONE`, aim/optics/weapon direction, interact/actions) and read structured QA telemetry (`eyePos`, `velocity`, `getAllHitPointsDamage` / `HandleDamage` contact deltas, collision/walk-through detection, and stance-accurate `eyePos`/`weaponDirection` LOS & shoot-over-cover checks paired with first-person `vision_screenshot`).
- [ ] **Agent Skills (`SKILL.md`)**: Ship concise, reusable agent skills covering `tbd_mcp` multi-instance workflows (launching/discovering Arma 3 instances, deterministic MP lobby slotting & continue, 3DEN menu/asset/attribute editing, SQF evaluation, RPT log verification, and screenshot-assisted playtesting).

## Credits

*   **Author**: Darkforce
*   **Coding Help**: Antigravity
*   **License**: [APL-SA](LICENSE.md)
