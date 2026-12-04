//! Auto-generated MCP, OpenAI Function-Calling, and OpenAPI 3.1.0 tool catalogs
//! derived directly from `schemars` protocol types.

use crate::messages::agent_sessions::{
    AgentEventsPollRequest, CancelAgentTurnRequest, ForkAgentSessionRequest,
    GetSessionTranscriptRequest, ListAgentProvidersRequest, ListAgentSessionsRequest,
    RespondElicitationRequest, RespondPermissionRequest, ResumeAgentSessionRequest,
    SendAgentPromptRequest, SetAgentConfigRequest, SetAgentModeRequest, StartAgentSessionRequest,
    StopAgentSessionRequest,
};
use crate::messages::ai_bridge::EventsWaitRequest;
use crate::messages::assets::{AssetsSearchRequest, VehicleSpecRequest};
use crate::messages::editor::{
    ApplyOpsRequest, ClearOverlayRequest, DrawOverlayRequest, ExportSwtRequest, GetContextRequest,
    InspectZoneRequest, SetFocusZoneRequest,
};
use crate::messages::lobby::{LobbyContinueRequest, LobbyGetStateRequest, LobbySelectSlotRequest};
use crate::messages::mobility::{
    ClashPointsRequest, FindLzsRequest, RaceMatrixRequest, SolveRouteRequest,
};
use crate::messages::session_control::{
    EvalSqfRequest, ListInstancesRequest, ReadRptRequest, SessionControlRequest,
    SessionStatusRequest,
};
use crate::messages::terrain::{
    CheckLosRequest, FindOverwatchRequest, ImportWrpRequest, MapDigestRequest, ViewshedRequest,
};
use crate::messages::ui::{InspectDisplayRequest, ListDisplaysRequest, UiInteractRequest};
use crate::messages::vision::{VisionCaptureInfoRequest, VisionScreenshotRequest};
use schemars::{JsonSchema, schema_for};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

/// Empty JSON object parameter schema used by zero-argument status tools.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct EmptyToolParams {}

/// Canonical tool definition shared across MCP (`stdio` + `/mcp`), OpenAI (`/tools/openai.json`),
/// OpenAPI (`/openapi.json`), and JSON-RPC (`POST /rpc`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AiToolDescriptor {
    /// Agent-safe function name (`^[a-z0-9_]+$`, for example `"terrain_check_los"`).
    pub name: String,
    /// Underlying `<subsystem>.<action>` router method (for example `"terrain.check_los"`).
    pub rpc_method: String,
    /// Concise action-oriented description for LLM tool selection.
    pub description: String,
    /// Self-contained JSON Schema (`"type": "object"`) with all local `$ref` definitions inlined.
    pub input_schema: Value,
}

/// Resolves either an underscore tool name (`"terrain_check_los"`) or a dotted method name
/// (`"terrain.check_los"`) to its canonical `<subsystem>.<action>` router method.
pub fn resolve_tool_or_method(name_or_method: &str) -> String {
    let trimmed = name_or_method.trim();
    if trimmed.contains('.') {
        return trimmed.to_string();
    }
    for prefix in [
        "ai_bridge_",
        "agents_",
        "terrain_",
        "mobility_",
        "editor_",
        "assets_",
        "vision_",
        "session_",
        "ui_",
        "lobby_",
        "db_",
        "core_",
    ] {
        if let Some(rest) = trimmed.strip_prefix(prefix) {
            let ns = &prefix[..prefix.len() - 1];
            return format!("{ns}.{rest}");
        }
    }
    trimmed.to_string()
}

/// Builds the complete list of universal AI planning, terrain, mobility, agent, and 3DEN editor tools.
pub fn build_ai_tools_catalog() -> Vec<AiToolDescriptor> {
    vec![
        tool::<EmptyToolParams>(
            "ai_bridge_status",
            "ai_bridge.status",
            "Check Arma 3 Eden Editor live bridge connectivity, active map/mission name, loopback port, and cached terrain tile count.",
        ),
        tool::<EventsWaitRequest>(
            "ai_bridge_wait_events",
            "ai_bridge.wait_events",
            "Long-poll for interactive 'Ask AI' prompts and cursor/probe context submitted by the user inside 3DEN (Right-Click -> Ask AI or Ctrl+Shift+A).",
        ),
        tool::<ListAgentProvidersRequest>(
            "agents_list_providers",
            "agents.list_providers",
            "Discover installed Agent Client Protocol (ACP) AI providers on this computer (Claude Code, Antigravity, Gemini CLI, Codex, OpenCode, Goose, Qwen) and their connection capabilities.",
        ),
        tool::<ListAgentSessionsRequest>(
            "agents_list_sessions",
            "agents.list_sessions",
            "List existing AI agent sessions discovered across this computer (ACP remote sessions and local agent logs), sorted newest first with optional provider, directory, and text filters.",
        ),
        tool::<GetSessionTranscriptRequest>(
            "agents_get_session_transcript",
            "agents.get_session_transcript",
            "Read the structured conversation and tool-call transcript of a discovered local or live AI agent session.",
        ),
        tool::<StartAgentSessionRequest>(
            "agents_start_session",
            "agents.start_session",
            "Start a new live ACP agent session on a warm multiplexed provider hub with TBD 3den Tools MCP auto-wired.",
        ),
        tool::<ResumeAgentSessionRequest>(
            "agents_resume_session",
            "agents.resume_session",
            "Resume or load an existing session on this computer into a live interactive ACP session with TBD 3den Tools MCP auto-wired.",
        ),
        tool::<ForkAgentSessionRequest>(
            "agents_fork_session",
            "agents.fork_session",
            "Fork an active live ACP agent session into an independent branch.",
        ),
        tool::<SendAgentPromptRequest>(
            "agents_send_prompt",
            "agents.send_prompt",
            "Send a prompt (or mid-turn follow-up) directly to a live ACP agent session, optionally enriched with current 3DEN editor context.",
        ),
        tool::<CancelAgentTurnRequest>(
            "agents_cancel_turn",
            "agents.cancel_turn",
            "Cancel the currently running turn on a live ACP agent session.",
        ),
        tool::<SetAgentModeRequest>(
            "agents_set_mode",
            "agents.set_mode",
            "Switch the active ACP mode (for example Plan or Code) on a live agent session.",
        ),
        tool::<SetAgentConfigRequest>(
            "agents_set_config",
            "agents.set_config",
            "Update an ACP session configuration option (such as model or reasoning level).",
        ),
        tool::<RespondPermissionRequest>(
            "agents_respond_permission",
            "agents.respond_permission",
            "Answer a pending interactive permission prompt on a live ACP agent session.",
        ),
        tool::<RespondElicitationRequest>(
            "agents_respond_elicitation",
            "agents.respond_elicitation",
            "Answer a pending interactive elicitation prompt on a live ACP agent session.",
        ),
        tool::<StopAgentSessionRequest>(
            "agents_stop_session",
            "agents.stop_session",
            "Close and detach a live ACP agent session.",
        ),
        tool::<AgentEventsPollRequest>(
            "agents_poll_events",
            "agents.poll_events",
            "Poll or long-poll structured real-time ACP events (assistant text deltas, tool calls, permissions, session status) from live agent sessions.",
        ),
        tool::<MapDigestRequest>(
            "terrain_map_digest",
            "terrain.map_digest",
            "Return a compact whole-map topological summary of the loaded Arma 3 terrain: world size, elevation range, water coverage, towns/bases, airfields, prominent peaks, road corridors, and bridges.",
        ),
        tool::<CheckLosRequest>(
            "terrain_check_los",
            "terrain.check_los",
            "Check 3D line-of-sight (single ray or batch) across split-quad terrain, foliage, buildings, and placed mission objects, fused with live Arma 3 lineIntersectsSurfaces/checkVisibility when 3DEN is open.",
        ),
        tool::<ViewshedRequest>(
            "terrain_viewshed",
            "terrain.viewshed",
            "Compute a 360-degree 3D viewshed grid and 8-compass-sector visibility breakdown from an observer position and height AGL.",
        ),
        tool::<FindOverwatchRequest>(
            "terrain_find_overwatch",
            "terrain.find_overwatch",
            "Find and score the best hull-down reverse-slope and cover-concealed overwatch firing positions covering a target coordinate, optionally marking them in 3DEN.",
        ),
        tool::<ImportWrpRequest>(
            "terrain_import_wrp",
            "terrain.import_wrp",
            "Optionally bulk-import an unencrypted Arma 3 .wrp or .pbo terrain file (OPRW heightmap, static 3D objects, and roads.shp) into the spatial terrain cache.",
        ),
        tool::<SolveRouteRequest>(
            "mobility_solve_route",
            "mobility.solve_route",
            "Compute a physics-grounded vehicle, helicopter, or infantry route and minute-by-minute arrival profile using live CfgVehicles parameters, Meijster 2D EDT obstacle clearances, and Any-Angle Lazy Theta* ('terrain', 'offroad', 'tactical', or 'road' mode).",
        ),
        tool::<FindLzsRequest>(
            "mobility_find_lzs",
            "mobility.find_lzs",
            "Locate the closest physically rotor-clear helicopter landing zone (fast_lz), 3D-LOS terrain-masked NOE landing zone (masked_lz), and concealed ground dismount rally point around an objective.",
        ),
        tool::<RaceMatrixRequest>(
            "mobility_race_matrix",
            "mobility.race_matrix",
            "Compute an Objective Arrival Race Matrix comparing opposing force packets across multiple mission objectives, identifying first-to-arrive winners and time margins.",
        ),
        tool::<ClashPointsRequest>(
            "mobility_clash_points",
            "mobility.clash_points",
            "Predict equal-time meeting-engagement clash points along corridors where two opposing maneuver forces arrive simultaneously.",
        ),
        tool::<GetContextRequest>(
            "editor_get_context",
            "editor.get_context",
            "Read live 3DEN editor context: 3D camera, 2D map center, selected units/groups/vehicles/markers/triggers, active AI Focus Zone, and any user Alt+Click viewshed or Alt+Drag sightline probe.",
        ),
        tool::<SetFocusZoneRequest>(
            "editor_set_focus_zone",
            "editor.set_focus_zone",
            "Set or clear the highlighted AI Focus Zone (oriented rectangle or polygon) in 3DEN's 2D Map and 3D Viewport.",
        ),
        tool::<InspectZoneRequest>(
            "editor_inspect_zone",
            "editor.inspect_zone",
            "Inspect terrain slope/elevation, surface friction breakdown, enterable buildings (with buildingPos counts), tree/wall/rock cover, road exits, and placed 3DEN entities inside a focus zone.",
        ),
        tool::<DrawOverlayRequest>(
            "editor_draw_overlay",
            "editor.draw_overlay",
            "Draw non-destructive tactical icons, area rectangles/ellipses, 3D comments, and vector polyline routes inside 3DEN's [TBD AI Overlay] layer (single-step Ctrl+Z undoable, auto-cleaned on Play/Export).",
        ),
        tool::<ClearOverlayRequest>(
            "editor_clear_overlay",
            "editor.clear_overlay",
            "Clear the [TBD AI Overlay] 3DEN layer, dynamic route polylines, and optionally active focus/LOS probes.",
        ),
        tool::<ExportSwtRequest>(
            "editor_export_swt",
            "editor.export_swt",
            "Compile routes, tactical cards, and Squad/Vehicle ORBAT sidebars into a Sweet Markers (swt_markers_a3) clipboard string (<=500 items, ;-sanitized, 2D text-collision audited) using live modset CfgMarkers/CfgMarkerColors.",
        ),
        tool::<ApplyOpsRequest>(
            "editor_apply_ops",
            "editor.apply_ops",
            "Execute atomic Ctrl+Z-safe 3DEN scene mutations: place CSO-aware objects/units/vehicles, spawn saved compositions from the Global Library, move/delete entities, add waypoints, or focus the camera.",
        ),
        tool::<AssetsSearchRequest>(
            "assets_search",
            "assets.search",
            "Search all loaded modset CfgVehicles classes by keyword, side, simulation type, or passenger seat capacity.",
        ),
        tool::<VehicleSpecRequest>(
            "assets_vehicle_spec",
            "assets.vehicle_spec",
            "Query exact CfgVehicles physics, dimensions, rotor radius, mass, terrainCoef, and crew/cargo seat counts for any class in the loaded modset.",
        ),
        tool::<VisionCaptureInfoRequest>(
            "vision_capture_info",
            "vision.capture_info",
            "Optionally aim the 3DEN camera at a target coordinate and return viewport framing and active Focus Zone metadata.",
        ),
        tool::<VisionScreenshotRequest>(
            "vision_screenshot",
            "vision.screenshot",
            "Capture a live PNG screenshot of this Arma 3 window (including menus, MP lobby, 3DEN, live mission, and script error popups) to disk and optionally as base64/MCP image.",
        ),
        tool::<SessionStatusRequest>(
            "session_status",
            "session.status",
            "Inspect the current Arma 3 / 3DEN / MP Lobby / Live Mission session lifecycle state, network role, open displays, and RPT path.",
        ),
        tool::<SessionControlRequest>(
            "session_control",
            "session.control",
            "Trigger high-level Arma 3 session actions (save mission, start SP preview, start hosted MP preview, or end mission).",
        ),
        tool::<EvalSqfRequest>(
            "session_eval_sqf",
            "session.eval_sqf",
            "Compile and execute SQF code in the live Arma 3 instance with Debug Console semantics ('local', 'server', or 'global') and return the structured JSON value or exception.",
        ),
        tool::<ReadRptRequest>(
            "session_read_rpt",
            "session.read_rpt",
            "Read, incrementally tail (via since_offset), or filter this Arma 3 instance's .rpt log file and detect script errors.",
        ),
        tool::<ListInstancesRequest>(
            "session_list_instances",
            "session.list_instances",
            "Discover all running Arma 3 instances hosting the TBD loopback bridge across consecutive ports (19833..19848) with their port, PID, mode, mission, and network role.",
        ),
        tool::<ListDisplaysRequest>(
            "ui_list_displays",
            "ui.list_displays",
            "List all currently open Arma 3 UI displays (Main Menu, 3DEN, Host Settings, MP Lobby, Briefing, Live Mission, error popups) with their numeric IDDs and control counts.",
        ),
        tool::<InspectDisplayRequest>(
            "ui_inspect_display",
            "ui.inspect_display",
            "Inspect controls inside an open Arma 3 display by IDD (IDC, class name, type, text, tooltip, shown/enabled state, position, and listbox/treeview state).",
        ),
        tool::<UiInteractRequest>(
            "ui_interact",
            "ui.interact",
            "Interact with an open Arma 3 UI display or control (activate button, set text, select listbox/treeview row, toggle checkbox, focus control, or close display).",
        ),
        tool::<LobbyGetStateRequest>(
            "lobby_get_state",
            "lobby.get_state",
            "Deterministically read the complete MP Role Assignment lobby: all sides (BLUFOR/OPFOR/INDFOR/CIV/Virtual), all squads and ordered role slots regardless of scroll position, ordered player list with sides and slotting status, and Continue/OK readiness.",
        ),
        tool::<LobbySelectSlotRequest>(
            "lobby_select_slot",
            "lobby.select_slot",
            "Deterministically slot the local player into a role by side, squad, and role (scroll-independent, no fragile pixel clicks), detect if the slot is already occupied, and return the refreshed lobby state.",
        ),
        tool::<LobbyContinueRequest>(
            "lobby_continue",
            "lobby.continue",
            "Deterministically advance from Host Settings, MP Role Assignment (verifying OK is enabled), or Briefing into the next screen / live mission.",
        ),
    ]
}

/// Renders MCP `tools/list` JSON array (`[{"name", "description", "inputSchema"}, ...]`).
pub fn build_mcp_tools_json() -> Value {
    let list: Vec<Value> = build_ai_tools_catalog()
        .into_iter()
        .map(|t| {
            json!({
                "name": t.name,
                "description": t.description,
                "inputSchema": t.input_schema,
            })
        })
        .collect();
    Value::Array(list)
}

/// Renders OpenAI / Ollama / LM Studio / `llama.cpp` function-calling tools payload (`GET /tools/openai.json`).
pub fn build_openai_tools_json() -> Value {
    let tools: Vec<Value> = build_ai_tools_catalog()
        .into_iter()
        .map(|t| {
            json!({
                "type": "function",
                "function": {
                    "name": t.name,
                    "description": t.description,
                    "parameters": t.input_schema,
                }
            })
        })
        .collect();
    json!({ "tools": tools })
}

/// Renders an OpenAPI 3.1.0 specification document (`GET /openapi.json`) exposing every tool
/// as a typed `POST /rpc/{tool_name}` operation plus `/status`, `/rpc`, and `/events/wait`.
pub fn build_openapi_spec_json(port: u16) -> Value {
    let mut paths = Map::new();

    paths.insert(
        "/status".to_string(),
        json!({
            "get": {
                "operationId": "get_bridge_status",
                "summary": "Check Arma 3 3DEN AI Bridge live status",
                "responses": { "200": { "description": "Bridge status JSON" } }
            }
        }),
    );

    paths.insert(
        "/events/wait".to_string(),
        json!({
            "get": {
                "operationId": "wait_ask_ai_events",
                "summary": "Long-poll for 3DEN 'Ask AI' context menu and Ctrl+Shift+A prompts",
                "parameters": [
                    {
                        "name": "after",
                        "in": "query",
                        "required": false,
                        "schema": { "type": "integer", "minimum": 0, "default": 0 }
                    },
                    {
                        "name": "timeout_ms",
                        "in": "query",
                        "required": false,
                        "schema": { "type": "integer", "minimum": 0, "maximum": 30000, "default": 15000 }
                    }
                ],
                "responses": { "200": { "description": "Sequenced Ask AI events" } }
            }
        }),
    );

    for t in build_ai_tools_catalog() {
        let route = format!("/rpc/{}", t.name);
        paths.insert(
            route,
            json!({
                "post": {
                    "operationId": t.name,
                    "summary": t.description,
                    "x-rpc-method": t.rpc_method,
                    "requestBody": {
                        "required": true,
                        "content": { "application/json": { "schema": t.input_schema } }
                    },
                    "responses": { "200": { "description": "Structured ResponseEnvelope JSON" } }
                }
            }),
        );
    }

    json!({
        "openapi": "3.1.0",
        "info": {
            "title": "TBD 3den Tools — Universal Arma 3 AI Bridge & Tactical Planning API",
            "version": env!("CARGO_PKG_VERSION"),
            "description": "Map-agnostic and modset-agnostic Arma 3 Eden Editor (3DEN) tactical planning, 3D LOS/viewshed/overwatch, CfgVehicles Meijster EDT + Lazy Theta* mobility, Sweet Markers briefing, ACP agent sessions, and CSO-aware scene editing API."
        },
        "servers": [{ "url": format!("http://127.0.0.1:{port}") }],
        "paths": Value::Object(paths)
    })
}

fn tool<T: JsonSchema>(name: &str, rpc_method: &str, description: &str) -> AiToolDescriptor {
    let raw = serde_json::to_value(schema_for!(T)).expect("tool input schema must serialize");
    let defs = raw
        .get("definitions")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let mut inlined = inline_refs(&raw, &defs, 0);
    if let Some(obj) = inlined.as_object_mut() {
        obj.remove("$schema");
        obj.remove("definitions");
        obj.remove("title");
        obj.entry("type".to_string())
            .or_insert_with(|| Value::String("object".to_string()));
        obj.entry("properties".to_string())
            .or_insert_with(|| Value::Object(Map::new()));
    }
    AiToolDescriptor {
        name: name.to_string(),
        rpc_method: rpc_method.to_string(),
        description: description.to_string(),
        input_schema: inlined,
    }
}

fn inline_refs(node: &Value, defs: &Map<String, Value>, depth: usize) -> Value {
    if depth > 16 {
        return node.clone();
    }
    match node {
        Value::Object(map) => {
            if let Some(Value::String(r)) = map.get("$ref")
                && let Some(def_name) = r.strip_prefix("#/definitions/")
                && let Some(target) = defs.get(def_name)
            {
                let mut resolved = inline_refs(target, defs, depth + 1);
                if let Some(res_obj) = resolved.as_object_mut() {
                    for (k, v) in map {
                        if k != "$ref" && !res_obj.contains_key(k) {
                            res_obj.insert(k.clone(), inline_refs(v, defs, depth + 1));
                        }
                    }
                }
                return resolved;
            }
            let mut out = Map::with_capacity(map.len());
            for (k, v) in map {
                out.insert(k.clone(), inline_refs(v, defs, depth + 1));
            }
            Value::Object(out)
        }
        Value::Array(arr) => Value::Array(
            arr.iter()
                .map(|v| inline_refs(v, defs, depth + 1))
                .collect(),
        ),
        other => other.clone(),
    }
}
