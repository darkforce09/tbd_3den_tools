//! Canonical JSON Schema bundle generation and CI drift verification.

use crate::envelope::{
    CallbackEnvelope, ChunkFetchRequest, CorePingResponse, RequestEnvelope, ResponseEnvelope,
};
use crate::subsystems::ai_bridge::{
    BridgeCompleteRequest, BridgeCompleteResponse, BridgeConfigureRequest, BridgePollResponse,
    BridgePushContextRequest, BridgePushContextResponse, BridgePushEventRequest,
    BridgePushEventResponse, BridgeStatusResponse, EventsWaitRequest, EventsWaitResponse,
};
use crate::subsystems::assets::{
    AssetsSearchRequest, AssetsSearchResponse, VehicleSpecRequest, VehicleSpecResponse,
};
use crate::subsystems::db::{
    DbDeleteRequest, DbDeleteResponse, DbListResponse, DbReadRequest, DbReadResponse,
    DbWriteRequest, DbWriteResponse,
};
use crate::subsystems::editor::{
    ApplyOpsRequest, ApplyOpsResponse, ClearOverlayRequest, ClearOverlayResponse,
    DrawOverlayRequest, DrawOverlayResponse, EditorContextSnapshot, ExportSwtRequest,
    ExportSwtResponse, GetContextRequest, InspectZoneRequest, InspectZoneResponse,
    SetFocusZoneRequest, SetFocusZoneResponse,
};
use crate::subsystems::mobility::{
    ClashPointsRequest, ClashPointsResponse, FindLzsRequest, FindLzsResponse, RaceMatrixRequest,
    RaceMatrixResponse, SolveRouteRequest, SolveRouteResponse,
};
use crate::subsystems::session::{
    SessionControlRequest, SessionControlResponse, SessionStatusRequest, SessionStatusResponse,
};
use crate::subsystems::terrain::{
    CheckLosRequest, CheckLosResponse, FindOverwatchRequest, FindOverwatchResponse,
    ImportWrpRequest, ImportWrpResponse, MapDigestRequest, MapDigestResponse, UploadTilesRequest,
    UploadTilesResponse, ViewshedRequest, ViewshedResponse, WorldInitPayload, WorldInitResponse,
};
use crate::subsystems::vision::{VisionCaptureInfoRequest, VisionCaptureInfoResponse};
use crate::tools_catalog::build_ai_tools_catalog;
use schemars::{schema_for, JsonSchema};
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
    /// `session.status` request parameters.
    pub session_status_request: SessionStatusRequest,
    /// `session.status` response payload.
    pub session_status_response: SessionStatusResponse,
    /// `session.control` request parameters.
    pub session_control_request: SessionControlRequest,
    /// `session.control` response payload.
    pub session_control_response: SessionControlResponse,
}

/// Renders the canonical pretty-printed JSON Schema for the IPC protocol.
pub fn generate_protocol_schema_json() -> String {
    let root = schema_for!(IpcProtocolSchemaCatalog);
    let mut json =
        serde_json::to_string_pretty(&root).expect("protocol JSON Schema must serialize");
    json.push('\n');
    json
}

/// Renders the canonical pretty-printed JSON catalog of all MCP / OpenAI / OpenAPI AI tools.
pub fn generate_ai_tools_schema_json() -> String {
    let catalog = build_ai_tools_catalog();
    let mut json =
        serde_json::to_string_pretty(&catalog).expect("AI tools schema catalog must serialize");
    json.push('\n');
    json
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn assert_schema_file_matches(rel_path: &str, expected: &str) {
        let schema_path = Path::new(env!("CARGO_MANIFEST_DIR")).join(rel_path);
        if std::env::var_os("UPDATE_SCHEMA").is_some() {
            if let Some(parent) = schema_path.parent() {
                std::fs::create_dir_all(parent).expect("create schemas directory");
            }
            std::fs::write(&schema_path, expected).expect("write committed schema file");
        }
        let committed = std::fs::read_to_string(&schema_path).unwrap_or_else(|err| {
            panic!(
                "failed to read committed schema at {} (set UPDATE_SCHEMA=1 to regenerate): {}",
                schema_path.display(),
                err
            )
        });
        assert_eq!(
            committed,
            expected,
            "{} is out of sync with crates/protocol types (set UPDATE_SCHEMA=1 to regenerate)",
            schema_path.display()
        );
    }

    #[test]
    fn committed_schema_matches_protocol_types() {
        assert_schema_file_matches(
            "../../schemas/ipc_protocol.schema.json",
            &generate_protocol_schema_json(),
        );
        assert_schema_file_matches(
            "../../schemas/ai_tools.schema.json",
            &generate_ai_tools_schema_json(),
        );
    }
}
