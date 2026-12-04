# Changelog

All notable changes to TBD 3den Tools are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/).

## [3.1.0] - 2026-12-04

### Added
- Live 3DEN AI Bridge & Tactical Planning Suite hosted inside `tbd_3den_tools_x64.dll` with standalone `tbd_mcp.exe` (`stdio` and Streamable HTTP MCP, OpenAPI 3.1, OpenAI tool-calling, JSON-RPC, and direct ACP session hosting).
- Hybrid per-world terrain, surface, road, and building obstacle caching (`tbd_terrain_cache/<world>.db`) with 3D LOS, 360-degree viewsheds, overwatch ranking, PhysX ground routing, rotary NOE/LZ scanning, race matrices, and clash points.
- Interactive 3DEN probes (`Alt+Click` viewshed, `Alt+Drag` 3D sightline, `Alt+Shift+Drag` AI Focus Zone), `"Ask AI"` dialog (`Ctrl+Shift+A`), non-destructive `[TBD AI Overlay]` stashing, and Sweet Markers (`swt_markers_a3`) clipboard export.
- External Mod Tool SDK: other mods declare AI tools in `CfgTBDTools` or register them at runtime with the `tbd_3den_tools_registerTool` CBA event, with no `requiredAddons` dependency. The tools are exposed as `ext_<name>` over MCP (with `notifications/tools/list_changed`), OpenAI and OpenAPI.
- Steam Workshop publishing configuration via HEMTT 1.24.0 (`.hemtt/publish.toml`, `meta.cpp`, `DESCRIPTION.md`, `CHANGELOG.md`).

### Changed
- Modularized addons under `TBD Tools` (`main`, `cso`, `library`, `ai_bridge`) backed by the pure-Rust `tbd_3den_tools_x64.dll` extension.
- Automatic, non-destructive migration of existing `TBD_DB.db` composition libraries into `tbd_3den_tools.db` on first load while keeping `TBD_DB.db` intact as a backup.
