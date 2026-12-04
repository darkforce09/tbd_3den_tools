//! Canonical JSON Schema bundle generation and CI drift verification.

use crate::catalog::ai_tool_registry::build_ai_tools_catalog;
use crate::catalog::screen_schema_catalog::ScreenSchemaCatalog;
use crate::messages::agent_sessions::{
    AgentEventsPollRequest, AgentEventsPollResponse, CancelAgentTurnRequest,
    CancelAgentTurnResponse, ForkAgentSessionRequest, GetSessionTranscriptRequest,
    GetSessionTranscriptResponse, ListAgentProvidersRequest, ListAgentProvidersResponse,
    ListAgentSessionsRequest, ListAgentSessionsResponse, RespondElicitationRequest,
    RespondPermissionRequest, ResumeAgentSessionRequest, SendAgentPromptRequest,
    SendAgentPromptResponse, SetAgentConfigRequest, SetAgentModeRequest, StartAgentSessionRequest,
    StartAgentSessionResponse, StopAgentSessionRequest, StopAgentSessionResponse,
};
use crate::messages::ai_bridge::{
    BridgeCompleteRequest, BridgeCompleteResponse, BridgeConfigureRequest, BridgePollResponse,
    BridgePushContextRequest, BridgePushContextResponse, BridgePushEventRequest,
    BridgePushEventResponse, BridgeStatusResponse, EventsWaitRequest, EventsWaitResponse,
    ExternalToolsResponse, InvokeExternalToolRequest, SetExternalToolsRequest,
    SetExternalToolsResponse, ToolsChangedWaitRequest,
};
use crate::messages::assets::{
    AssetsSearchRequest, AssetsSearchResponse, VehicleSpecRequest, VehicleSpecResponse,
};
use crate::messages::composition_library::{
    DbDeleteRequest, DbDeleteResponse, DbListResponse, DbReadRequest, DbReadResponse,
    DbWriteRequest, DbWriteResponse,
};
use crate::messages::editor::{
    ApplyOpsRequest, ApplyOpsResponse, ClearOverlayRequest, ClearOverlayResponse,
    DrawOverlayRequest, DrawOverlayResponse, EditorContextSnapshot, ExportSwtRequest,
    ExportSwtResponse, GetContextRequest, InspectZoneRequest, InspectZoneResponse,
    SetFocusZoneRequest, SetFocusZoneResponse,
};
use crate::messages::lobby::{
    LobbyContinueRequest, LobbyContinueResponse, LobbyGetStateRequest, LobbySelectSlotRequest,
    LobbySelectSlotResponse, LobbyStateResponse,
};
use crate::messages::mobility::{
    ClashPointsRequest, ClashPointsResponse, FindLzsRequest, FindLzsResponse, RaceMatrixRequest,
    RaceMatrixResponse, SolveRouteRequest, SolveRouteResponse,
};
use crate::messages::session_control::{
    EvalSqfRequest, EvalSqfResponse, ListInstancesRequest, ListInstancesResponse, ReadRptRequest,
    ReadRptResponse, SessionControlRequest, SessionControlResponse, SessionStatusRequest,
    SessionStatusResponse,
};
use crate::messages::terrain::{
    CheckLosRequest, CheckLosResponse, FindOverwatchRequest, FindOverwatchResponse,
    ImportWrpRequest, ImportWrpResponse, MapDigestRequest, MapDigestResponse, UploadTilesRequest,
    UploadTilesResponse, ViewshedRequest, ViewshedResponse, WorldInitPayload, WorldInitResponse,
};
use crate::messages::ui::{
    InspectDisplayRequest, InspectDisplayResponse, ListDisplaysRequest, ListDisplaysResponse,
    UiInteractRequest, UiInteractResponse,
};
use crate::messages::vision::{
    VisionCaptureInfoRequest, VisionCaptureInfoResponse, VisionScreenshotRequest,
    VisionScreenshotResponse,
};
use crate::wire::{
    CallbackEnvelope, ChunkFetchRequest, CorePingResponse, RequestEnvelope, ResponseEnvelope,
};
use schemars::{JsonSchema, schema_for};
use serde::{Deserialize, Serialize};

/// Aggregated catalog of all IPC protocol envelopes and subsystem payloads so
/// `schemars` emits one self-contained JSON Schema document.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct IpcProtocolSchemaCatalog {
    /// Inbound single-string JSON request envelope.
    pub request_envelope: RequestEnvelope,
    /// Outbound synchronous response envelope.
    pub response_envelope: ResponseEnvelope,
    /// Asynchronous `ExtensionCallback` push envelope.
    pub callback_envelope: CallbackEnvelope,
    /// `core.ping` / `core.version` response payload.
    pub core_ping_response: CorePingResponse,
    /// `chunk.fetch` request parameters.
    pub chunk_fetch_request: ChunkFetchRequest,
    /// `db.list` response payload.
    pub db_list_response: DbListResponse,
    /// `db.read` request parameters.
    pub db_read_request: DbReadRequest,
    /// `db.read` response payload.
    pub db_read_response: DbReadResponse,
    /// `db.write` request parameters.
    pub db_write_request: DbWriteRequest,
    /// `db.write` response payload.
    pub db_write_response: DbWriteResponse,
    /// `db.delete` request parameters.
    pub db_delete_request: DbDeleteRequest,
    /// `db.delete` response payload.
    pub db_delete_response: DbDeleteResponse,
    /// `ai_bridge.configure` request parameters.
    pub bridge_configure_request: BridgeConfigureRequest,
    /// `ai_bridge.status` response payload.
    pub bridge_status_response: BridgeStatusResponse,
    /// `ai_bridge.poll` response payload.
    pub bridge_poll_response: BridgePollResponse,
    /// `ai_bridge.complete` request parameters.
    pub bridge_complete_request: BridgeCompleteRequest,
    /// `ai_bridge.complete` response payload.
    pub bridge_complete_response: BridgeCompleteResponse,
    /// `ai_bridge.push_context` request parameters.
    pub bridge_push_context_request: BridgePushContextRequest,
    /// `ai_bridge.push_context` response payload.
    pub bridge_push_context_response: BridgePushContextResponse,
    /// `ai_bridge.push_event` request parameters.
    pub bridge_push_event_request: BridgePushEventRequest,
    /// `ai_bridge.push_event` response payload.
    pub bridge_push_event_response: BridgePushEventResponse,
    /// `ai_bridge.wait_events` request parameters.
    pub events_wait_request: EventsWaitRequest,
    /// `ai_bridge.wait_events` response payload.
    pub events_wait_response: EventsWaitResponse,
    /// `ai_bridge.set_external_tools` request parameters.
    pub set_external_tools_request: SetExternalToolsRequest,
    /// `ai_bridge.set_external_tools` response payload.
    pub set_external_tools_response: SetExternalToolsResponse,
    /// `ai_bridge.list_external_tools` / `ai_bridge.wait_tools_changed` response payload.
    pub external_tools_response: ExternalToolsResponse,
    /// `ai_bridge.wait_tools_changed` request parameters.
    pub tools_changed_wait_request: ToolsChangedWaitRequest,
    /// SQF RPC `invoke_external_tool` parameters.
    pub invoke_external_tool_request: InvokeExternalToolRequest,
    /// `agents.list_providers` request parameters.
    pub list_agent_providers_request: ListAgentProvidersRequest,
    /// `agents.list_providers` response payload.
    pub list_agent_providers_response: ListAgentProvidersResponse,
    /// `agents.list_sessions` request parameters.
    pub list_agent_sessions_request: ListAgentSessionsRequest,
    /// `agents.list_sessions` response payload.
    pub list_agent_sessions_response: ListAgentSessionsResponse,
    /// `agents.get_session_transcript` request parameters.
    pub get_session_transcript_request: GetSessionTranscriptRequest,
    /// `agents.get_session_transcript` response payload.
    pub get_session_transcript_response: GetSessionTranscriptResponse,
    /// `agents.start_session` request parameters.
    pub start_agent_session_request: StartAgentSessionRequest,
    /// `agents.resume_session` request parameters.
    pub resume_agent_session_request: ResumeAgentSessionRequest,
    /// `agents.fork_session` request parameters.
    pub fork_agent_session_request: ForkAgentSessionRequest,
    /// `agents.start_session` / `resume_session` / `fork_session` response payload.
    pub start_agent_session_response: StartAgentSessionResponse,
    /// `agents.send_prompt` request parameters.
    pub send_agent_prompt_request: SendAgentPromptRequest,
    /// `agents.send_prompt` response payload.
    pub send_agent_prompt_response: SendAgentPromptResponse,
    /// `agents.cancel_turn` request parameters.
    pub cancel_agent_turn_request: CancelAgentTurnRequest,
    /// `agents.cancel_turn` response payload.
    pub cancel_agent_turn_response: CancelAgentTurnResponse,
    /// `agents.set_mode` request parameters.
    pub set_agent_mode_request: SetAgentModeRequest,
    /// `agents.set_config` request parameters.
    pub set_agent_config_request: SetAgentConfigRequest,
    /// `agents.respond_permission` request parameters.
    pub respond_permission_request: RespondPermissionRequest,
    /// `agents.respond_elicitation` request parameters.
    pub respond_elicitation_request: RespondElicitationRequest,
    /// `agents.stop_session` request parameters.
    pub stop_agent_session_request: StopAgentSessionRequest,
    /// `agents.stop_session` response payload.
    pub stop_agent_session_response: StopAgentSessionResponse,
    /// `agents.poll_events` request parameters.
    pub agent_events_poll_request: AgentEventsPollRequest,
    /// `agents.poll_events` response payload.
    pub agent_events_poll_response: AgentEventsPollResponse,
    /// `terrain.init_world` request parameters.
    pub world_init_payload: WorldInitPayload,
    /// `terrain.init_world` response payload.
    pub world_init_response: WorldInitResponse,
    /// `terrain.upload_tiles` request parameters.
    pub upload_tiles_request: UploadTilesRequest,
    /// `terrain.upload_tiles` response payload.
    pub upload_tiles_response: UploadTilesResponse,
    /// `terrain.import_wrp` request parameters.
    pub import_wrp_request: ImportWrpRequest,
    /// `terrain.import_wrp` response payload.
    pub import_wrp_response: ImportWrpResponse,
    /// `terrain.map_digest` request parameters.
    pub map_digest_request: MapDigestRequest,
    /// `terrain.map_digest` response payload.
    pub map_digest_response: MapDigestResponse,
    /// `terrain.check_los` request parameters.
    pub check_los_request: CheckLosRequest,
    /// `terrain.check_los` response payload.
    pub check_los_response: CheckLosResponse,
    /// `terrain.viewshed` request parameters.
    pub viewshed_request: ViewshedRequest,
    /// `terrain.viewshed` response payload.
    pub viewshed_response: ViewshedResponse,
    /// `terrain.find_overwatch` request parameters.
    pub find_overwatch_request: FindOverwatchRequest,
    /// `terrain.find_overwatch` response payload.
    pub find_overwatch_response: FindOverwatchResponse,
    /// `mobility.solve_route` request parameters.
    pub solve_route_request: SolveRouteRequest,
    /// `mobility.solve_route` response payload.
    pub solve_route_response: SolveRouteResponse,
    /// `mobility.find_lzs` request parameters.
    pub find_lzs_request: FindLzsRequest,
    /// `mobility.find_lzs` response payload.
    pub find_lzs_response: FindLzsResponse,
    /// `mobility.race_matrix` request parameters.
    pub race_matrix_request: RaceMatrixRequest,
    /// `mobility.race_matrix` response payload.
    pub race_matrix_response: RaceMatrixResponse,
    /// `mobility.clash_points` request parameters.
    pub clash_points_request: ClashPointsRequest,
    /// `mobility.clash_points` response payload.
    pub clash_points_response: ClashPointsResponse,
    /// `editor.get_context` request parameters.
    pub get_context_request: GetContextRequest,
    /// `editor.get_context` response payload.
    pub editor_context_snapshot: EditorContextSnapshot,
    /// `editor.set_focus_zone` request parameters.
    pub set_focus_zone_request: SetFocusZoneRequest,
    /// `editor.set_focus_zone` response payload.
    pub set_focus_zone_response: SetFocusZoneResponse,
    /// `editor.inspect_zone` request parameters.
    pub inspect_zone_request: InspectZoneRequest,
    /// `editor.inspect_zone` response payload.
    pub inspect_zone_response: InspectZoneResponse,
    /// `editor.draw_overlay` request parameters.
    pub draw_overlay_request: DrawOverlayRequest,
    /// `editor.draw_overlay` response payload.
    pub draw_overlay_response: DrawOverlayResponse,
    /// `editor.clear_overlay` request parameters.
    pub clear_overlay_request: ClearOverlayRequest,
    /// `editor.clear_overlay` response payload.
    pub clear_overlay_response: ClearOverlayResponse,
    /// `editor.export_swt` request parameters.
    pub export_swt_request: ExportSwtRequest,
    /// `editor.export_swt` response payload.
    pub export_swt_response: ExportSwtResponse,
    /// `editor.apply_ops` request parameters.
    pub apply_ops_request: ApplyOpsRequest,
    /// `editor.apply_ops` response payload.
    pub apply_ops_response: ApplyOpsResponse,
    /// `assets.search` request parameters.
    pub assets_search_request: AssetsSearchRequest,
    /// `assets.search` response payload.
    pub assets_search_response: AssetsSearchResponse,
    /// `assets.vehicle_spec` request parameters.
    pub vehicle_spec_request: VehicleSpecRequest,
    /// `assets.vehicle_spec` response payload.
    pub vehicle_spec_response: VehicleSpecResponse,
    /// `vision.capture_info` request parameters.
    pub vision_capture_info_request: VisionCaptureInfoRequest,
    /// `vision.capture_info` response payload.
    pub vision_capture_info_response: VisionCaptureInfoResponse,
    /// `vision.screenshot` request parameters.
    pub vision_screenshot_request: VisionScreenshotRequest,
    /// `vision.screenshot` response payload.
    pub vision_screenshot_response: VisionScreenshotResponse,
    /// `session.status` request parameters.
    pub session_status_request: SessionStatusRequest,
    /// `session.status` response payload.
    pub session_status_response: SessionStatusResponse,
    /// `session.control` request parameters.
    pub session_control_request: SessionControlRequest,
    /// `session.control` response payload.
    pub session_control_response: SessionControlResponse,
    /// `session.eval_sqf` request parameters.
    pub eval_sqf_request: EvalSqfRequest,
    /// `session.eval_sqf` response payload.
    pub eval_sqf_response: EvalSqfResponse,
    /// `session.read_rpt` request parameters.
    pub read_rpt_request: ReadRptRequest,
    /// `session.read_rpt` response payload.
    pub read_rpt_response: ReadRptResponse,
    /// `session.list_instances` request parameters.
    pub list_instances_request: ListInstancesRequest,
    /// `session.list_instances` response payload.
    pub list_instances_response: ListInstancesResponse,
    /// `ui.list_displays` request parameters.
    pub list_displays_request: ListDisplaysRequest,
    /// `ui.list_displays` response payload.
    pub list_displays_response: ListDisplaysResponse,
    /// `ui.inspect_display` request parameters.
    pub inspect_display_request: InspectDisplayRequest,
    /// `ui.inspect_display` response payload.
    pub inspect_display_response: InspectDisplayResponse,
    /// `ui.interact` request parameters.
    pub ui_interact_request: UiInteractRequest,
    /// `ui.interact` response payload.
    pub ui_interact_response: UiInteractResponse,
    /// `lobby.get_state` request parameters.
    pub lobby_get_state_request: LobbyGetStateRequest,
    /// `lobby.get_state` response payload.
    pub lobby_state_response: LobbyStateResponse,
    /// `lobby.select_slot` request parameters.
    pub lobby_select_slot_request: LobbySelectSlotRequest,
    /// `lobby.select_slot` response payload.
    pub lobby_select_slot_response: LobbySelectSlotResponse,
    /// `lobby.continue` request parameters.
    pub lobby_continue_request: LobbyContinueRequest,
    /// `lobby.continue` response payload.
    pub lobby_continue_response: LobbyContinueResponse,
    /// Screen subsystem payloads (`editor` menu and asset browser, `attributes`, `menu`, `settings`).
    pub screens: ScreenSchemaCatalog,
}

/// Renders the canonical pretty-printed JSON Schema for the IPC protocol.
pub fn generate_protocol_schema_json() -> String {
    let root = schema_for!(IpcProtocolSchemaCatalog);
    let val = serde_json::to_value(&root).expect("protocol JSON Schema must convert to Value");
    let canonical = canonicalize_json(val);
    let mut json =
        serde_json::to_string_pretty(&canonical).expect("protocol JSON Schema must serialize");
    json.push('\n');
    json
}

/// Renders the canonical pretty-printed JSON catalog of all MCP / OpenAI / OpenAPI AI tools.
pub fn generate_ai_tools_schema_json() -> String {
    let catalog = build_ai_tools_catalog();
    let val = serde_json::to_value(&catalog).expect("AI tools catalog must convert to Value");
    let canonical = canonicalize_json(val);
    let mut json =
        serde_json::to_string_pretty(&canonical).expect("AI tools schema catalog must serialize");
    json.push('\n');
    json
}

/// Recursively sorts JSON object keys into lexicographical order so output is
/// byte-for-byte identical regardless of `serde_json/preserve_order` feature unification.
fn canonicalize_json(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Object(map) => {
            let mut sorted: std::collections::BTreeMap<String, serde_json::Value> =
                std::collections::BTreeMap::new();
            for (k, v) in map {
                sorted.insert(k, canonicalize_json(v));
            }
            let mut out = serde_json::Map::new();
            for (k, v) in sorted {
                out.insert(k, v);
            }
            serde_json::Value::Object(out)
        }
        serde_json::Value::Array(arr) => {
            serde_json::Value::Array(arr.into_iter().map(canonicalize_json).collect())
        }
        other => other,
    }
}
