# TBD 3den Tools

Eden Editor suite for mission optimization, cross-mission composition management, and live AI tactical planning in Arma 3 (`2.18+`, requires **@CBA_A3** `3.18+`).

## Features

### Custom Simple Objects (CSO)
Converts placed Eden objects into Simple Objects to improve mission frame rates while keeping missions editable.
- **Mass Conversion**: Handles thousands of placed objects in a single pass.
- **Attributes**:
  - **Align to Terrain**: Tilts simple objects to match terrain slope.
  - **Force Super Simple**: Removes physics (visual-only) for maximum frame rate; keeps basic collision when unchecked.
  - **Create Locally**: Spawns objects client-side for zero network overhead, or globally when unchecked.
- **Non-Destructive**: Compacted Game Logic entities restore back into editable Eden objects with layers and textures intact. Existing saved missions (`mission.sqm`) remain 100% compatible.

### Global Composition Library
Persistent library for saving and organizing compositions across missions.
- **SQLite Storage**: Backed by the `tbd_3den_tools_x64.dll` Rust extension (`tbd_3den_tools.db`).
- **Automatic Database Upgrade**: Existing `TBD_DB.db` composition libraries are automatically copied and migrated to `tbd_3den_tools.db` on first load while keeping `TBD_DB.db` untouched on disk as a backup.
- **Exact Positioning & Organization**: Preserves world-space coordinates, folders, inline renaming, and live search.

### AI Bridge & Tactical Planning Suite
Map-agnostic, modset-agnostic tactical planning engine hosted directly inside `tbd_3den_tools_x64.dll` (`127.0.0.1:19833`, configurable in **Addon Options > TBD 3den Tools > AI Bridge**) plus the standalone `tbd_mcp.exe` MCP CLI.
- **Universal Agent Connectivity**: Connect via `tbd_mcp.exe` (`stdio`) or `http://127.0.0.1:19833/mcp` (Streamable HTTP) from Claude Code, Claude Desktop, Gemini/Antigravity, Cursor, Windsurf, Cline, or OpenCode; plus OpenAPI 3.1, OpenAI tool-calling, JSON-RPC, and direct ACP session hosting.
- **Terrain, 3D LOS & Physics Mobility**: Streams and caches per-world terrain, surface friction, road/bridge, and building obstacle tiles; computes 3D sightlines, 360-degree viewsheds, hull-down overwatch positions, vehicle routing, helicopter NOE/LZ sites, race matrices, and meeting-engagement clash points.
- **Non-Destructive Overlays & Sweet Markers**: Projects temporary AI markers and routes onto `[TBD AI Overlay]` (`Ctrl+Z` safe) and automatically stashes them before scenario preview or mission save. Exports simplified routes, tactical cards, and ORBATs directly to the clipboard for Sweet Markers (`swt_markers_a3`).

### Development Utilities
- **Clipboard Export**: Exports standalone SQF spawn scripts or raw object arrays to the clipboard.
- **Game Logic Spawner**: Compacts marked objects into a self-contained Game Logic entity that spawns Simple Objects at mission start without requiring the mod on servers or clients.

## Usage

### Optimization
1. Select objects in Eden.
2. Enable **"Create as simple object?"** in Object Attributes (**State Special**).
3. Open **TBD Tools > CSO Operations** in the Eden menu bar.

### Global Library
1. Open **TBD Tools > TBD Global Library (Saved Groups)** (or right-click selected entities and choose **Save to Library**).
2. **Save**: Select entities in Eden, enter a composition name, and click **SAVE**.
3. **Load**: Select a saved composition in the tree and click **LOAD**.

### AI Bridge & Interactive 3DEN Tools
- `Alt + Left-Click`: Drop a 360-degree observer viewshed pin.
- `Alt + Left-Drag`: Measure a live 3D sightline across terrain, foliage, and buildings.
- `Alt + Shift + Left-Drag`: Draw and set the active **AI Focus Zone**.
- `Ctrl + Shift + A` (or right-click **Ask AI**): Queue a contextual prompt with cursor coordinates, slope, surface, hovered entity, and cover telemetry.

## Credits

- **Author**: Darkforce
- **Coding Help**: Antigravity
- **License**: APL-SA
- **GitHub**: https://github.com/darkforce09/tbd_3den_tools
