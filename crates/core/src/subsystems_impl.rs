//! Concrete [`SubsystemHandler`] implementations for `ai_bridge.*`, `terrain.*`,
//! `mobility.*`, `editor.*`, `assets.*`, `vision.*`, and `session.*`.

use crate::bridge::BridgeCoordinator;
use crate::db::DbManager;
use crate::mobility::{
    execute_clash_points, execute_find_lzs, execute_race_matrix, execute_solve_route,
    resolve_vehicle_spec,
};
use crate::router::Runtime;
use crate::swt::execute_export_swt;
use crate::terrain::{
    execute_check_los, execute_find_overwatch, execute_map_digest, execute_viewshed,
    WorldTerrainStore,
};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, OnceLock, Weak};
use std::time::Duration;
use tbd_protocol::subsystems::ai_bridge::{
    BridgeCompleteRequest, BridgeCompleteResponse, BridgeConfigureRequest, BridgePollResponse,
    BridgePushContextRequest, BridgePushContextResponse, BridgePushEventRequest,
    BridgePushEventResponse, EventsWaitRequest,
};
use tbd_protocol::subsystems::assets::{
    AssetsSearchRequest, AssetsSearchResponse, VehicleSpecRequest, VehicleSpecResponse,
};
use tbd_protocol::subsystems::editor::{
    ApplyOpsRequest, ApplyOpsResponse, CameraSnapshot, ClearOverlayRequest, ClearOverlayResponse,
    DrawOverlayRequest, DrawOverlayResponse, EditorContextSnapshot, EditorMutationOp,
    ExportSwtRequest, FocusZone, FocusZoneShape, GetContextRequest, InspectZoneRequest,
    InspectZoneResponse, SelectedCounts, SelectedEntities, SetFocusZoneRequest,
    SetFocusZoneResponse,
};
use tbd_protocol::subsystems::mobility::{
    ClashPointsRequest, FindLzsRequest, RaceMatrixRequest, SolveRouteRequest,
};
use tbd_protocol::subsystems::session::{
    SessionControlAction, SessionControlRequest, SessionControlResponse, SessionMode,
    SessionStatusRequest, SessionStatusResponse,
};
use tbd_protocol::subsystems::terrain::{
    BuildingFootprint, CheckLosRequest, FindOverwatchRequest, ImportWrpRequest, MapDigestRequest,
    ObstacleCategory, UploadTilesRequest, UploadTilesResponse, ViewshedRequest, WorldInitPayload,
};
use tbd_protocol::subsystems::vision::{VisionCaptureInfoRequest, VisionCaptureInfoResponse};
use tbd_protocol::subsystems::{
    SUBSYSTEM_AI_BRIDGE, SUBSYSTEM_ASSETS, SUBSYSTEM_EDITOR, SUBSYSTEM_MOBILITY, SUBSYSTEM_SESSION,
    SUBSYSTEM_TERRAIN, SUBSYSTEM_VISION,
};
use tbd_protocol::{ErrorCode, ProtocolError, SubsystemHandler};

/// Handler for `ai_bridge.*` coordination commands.
pub struct AiBridgeSubsystemHandler {
    coordinator: Arc<BridgeCoordinator>,
    terrain: Arc<WorldTerrainStore>,
    runtime_weak: OnceLock<Weak<Runtime>>,
}

impl AiBridgeSubsystemHandler {
    /// Creates a new [`AiBridgeSubsystemHandler`].
    pub fn new(coordinator: Arc<BridgeCoordinator>, terrain: Arc<WorldTerrainStore>) -> Self {
        Self {
            coordinator,
            terrain,
            runtime_weak: OnceLock::new(),
        }
    }

    /// Links the enclosing `Arc<Runtime>` so `ai_bridge.configure` can start/rebind `LoopbackServer`.
    pub fn bind_runtime(&self, weak: Weak<Runtime>) {
        let _ = self.runtime_weak.set(weak);
    }
}

impl SubsystemHandler for AiBridgeSubsystemHandler {
    fn namespace(&self) -> &'static str {
        SUBSYSTEM_AI_BRIDGE
    }

    fn dispatch(&self, action: &str, params: Value) -> Result<Value, ProtocolError> {
        match action {
            "configure" => {
                let req: BridgeConfigureRequest = parse_params("ai_bridge.configure", params)?;
                let (enabled, port) = self.coordinator.update_config(&req)?;
                if let Some(rt) = self.runtime_weak.get().and_then(Weak::upgrade) {
                    let _ = rt.http_server().configure(&rt, enabled, port)?;
                }
                self.dispatch("status", json!({}))
            }
            "status" => {
                let (wname, wsize, tiles) = self.terrain.summary();
                let (ver, subs) = if let Some(rt) = self.runtime_weak.get().and_then(Weak::upgrade)
                {
                    (rt.version().to_string(), rt.registered_subsystems())
                } else {
                    (env!("CARGO_PKG_VERSION").to_string(), Vec::new())
                };
                let snap = self
                    .coordinator
                    .status_snapshot(&ver, &wname, wsize, tiles, subs);
                to_json_val(snap)
            }
            "poll" => {
                let job = self.coordinator.poll_next_job();
                to_json_val(BridgePollResponse { job })
            }
            "complete" => {
                let req: BridgeCompleteRequest = parse_params("ai_bridge.complete", params)?;
                let accepted = self.coordinator.complete_job(req);
                to_json_val(BridgeCompleteResponse { accepted })
            }
            "push_context" => {
                let req: BridgePushContextRequest = parse_params("ai_bridge.push_context", params)?;
                self.coordinator.push_context(req.context);
                to_json_val(BridgePushContextResponse { updated: true })
            }
            "push_event" => {
                let req: BridgePushEventRequest = parse_params("ai_bridge.push_event", params)?;
                let seq = self.coordinator.push_ask_event(req.event);
                to_json_val(BridgePushEventResponse { seq })
            }
            "wait_events" => {
                let req: EventsWaitRequest = parse_params("ai_bridge.wait_events", params)?;
                let res = self.coordinator.wait_events(req.after_seq, req.timeout_ms);
                to_json_val(res)
            }
            other => Err(ProtocolError::new(
                ErrorCode::UnknownAction,
                format!("unknown ai_bridge action '{other}'"),
            )),
        }
    }
}

/// Handler for `terrain.*` spatial cache, LOS, viewshed, overwatch, and map digest tools.
pub struct TerrainSubsystemHandler {
    store: Arc<WorldTerrainStore>,
    coordinator: Arc<BridgeCoordinator>,
}

impl TerrainSubsystemHandler {
    /// Creates a new [`TerrainSubsystemHandler`].
    pub fn new(store: Arc<WorldTerrainStore>, coordinator: Arc<BridgeCoordinator>) -> Self {
        Self { store, coordinator }
    }
}

impl SubsystemHandler for TerrainSubsystemHandler {
    fn namespace(&self) -> &'static str {
        SUBSYSTEM_TERRAIN
    }

    fn dispatch(&self, action: &str, params: Value) -> Result<Value, ProtocolError> {
        match action {
            "init_world" => {
                let req: WorldInitPayload = parse_params("terrain.init_world", params)?;
                to_json_val(self.store.init_world(req)?)
            }
            "upload_tiles" => {
                let req: UploadTilesRequest = parse_params("terrain.upload_tiles", params)?;
                let total = self.store.ingest_tiles(&req.world_name, req.tiles)?;
                to_json_val(UploadTilesResponse {
                    total_cached_tiles: total,
                })
            }
            "import_wrp" => {
                let req: ImportWrpRequest = parse_params("terrain.import_wrp", params)?;
                to_json_val(
                    self.store
                        .import_wrp(&req.world_name, Path::new(&req.path))?,
                )
            }
            "map_digest" => {
                let req: MapDigestRequest = parse_params("terrain.map_digest", params)?;
                to_json_val(execute_map_digest(&self.store, &self.coordinator, req)?)
            }
            "check_los" => {
                let req: CheckLosRequest = parse_params("terrain.check_los", params)?;
                to_json_val(execute_check_los(&self.store, &self.coordinator, req)?)
            }
            "viewshed" => {
                let req: ViewshedRequest = parse_params("terrain.viewshed", params)?;
                to_json_val(execute_viewshed(&self.store, &self.coordinator, req)?)
            }
            "find_overwatch" => {
                let req: FindOverwatchRequest = parse_params("terrain.find_overwatch", params)?;
                to_json_val(execute_find_overwatch(&self.store, &self.coordinator, req)?)
            }
            other => Err(ProtocolError::new(
                ErrorCode::UnknownAction,
                format!("unknown terrain action '{other}'"),
            )),
        }
    }
}

/// Handler for `mobility.*` physics routing, helicopter NOE/LZ, race matrix, and clash points.
pub struct MobilitySubsystemHandler {
    store: Arc<WorldTerrainStore>,
    coordinator: Arc<BridgeCoordinator>,
}

impl MobilitySubsystemHandler {
    /// Creates a new [`MobilitySubsystemHandler`].
    pub fn new(store: Arc<WorldTerrainStore>, coordinator: Arc<BridgeCoordinator>) -> Self {
        Self { store, coordinator }
    }
}

impl SubsystemHandler for MobilitySubsystemHandler {
    fn namespace(&self) -> &'static str {
        SUBSYSTEM_MOBILITY
    }

    fn dispatch(&self, action: &str, params: Value) -> Result<Value, ProtocolError> {
        match action {
            "solve_route" => {
                let req: SolveRouteRequest = parse_params("mobility.solve_route", params)?;
                to_json_val(execute_solve_route(&self.store, &self.coordinator, req)?)
            }
            "find_lzs" => {
                let req: FindLzsRequest = parse_params("mobility.find_lzs", params)?;
                to_json_val(execute_find_lzs(&self.store, &self.coordinator, req)?)
            }
            "race_matrix" => {
                let req: RaceMatrixRequest = parse_params("mobility.race_matrix", params)?;
                to_json_val(execute_race_matrix(&self.store, &self.coordinator, req)?)
            }
            "clash_points" => {
                let req: ClashPointsRequest = parse_params("mobility.clash_points", params)?;
                to_json_val(execute_clash_points(&self.store, &self.coordinator, req)?)
            }
            other => Err(ProtocolError::new(
                ErrorCode::UnknownAction,
                format!("unknown mobility action '{other}'"),
            )),
        }
    }
}

/// Handler for `editor.*` live 3DEN context, focus zones, overlays, Sweet Markers, and CSO edits.
pub struct EditorSubsystemHandler {
    db: Arc<DbManager>,
    terrain: Arc<WorldTerrainStore>,
    coordinator: Arc<BridgeCoordinator>,
}

impl EditorSubsystemHandler {
    /// Creates a new [`EditorSubsystemHandler`].
    pub fn new(
        db: Arc<DbManager>,
        terrain: Arc<WorldTerrainStore>,
        coordinator: Arc<BridgeCoordinator>,
    ) -> Self {
        Self {
            db,
            terrain,
            coordinator,
        }
    }

    fn handle_get_context(
        &self,
        req: GetContextRequest,
    ) -> Result<EditorContextSnapshot, ProtocolError> {
        if req.refresh && self.coordinator.is_eden_live() {
            if let Ok(val) =
                self.coordinator
                    .call_sqf("get_context", json!({}), Duration::from_secs(5))
            {
                if let Ok(snap) = serde_json::from_value::<EditorContextSnapshot>(val) {
                    self.coordinator.push_context(snap.clone());
                    return Ok(snap);
                }
            }
        }
        if let Some(ctx) = self.coordinator.latest_context() {
            return Ok(ctx);
        }
        let (wname, wsize, _) = self.terrain.summary();
        Ok(EditorContextSnapshot {
            is_3den: false,
            is_preview: false,
            world_name: wname,
            world_size_m: wsize,
            mission_name: String::new(),
            tick_time: 0.0,
            camera: CameraSnapshot {
                pos_xy_asl: [0.0, 0.0, 0.0],
                alt_atl_m: 0.0,
                dir_vec: [0.0, 1.0, 0.0],
                look_target_xy_asl: [wsize * 0.5, wsize * 0.5, 0.0],
                map_center_xy_asl: [wsize * 0.5, wsize * 0.5, 0.0],
                map_open: false,
            },
            focus_zone: None,
            effective_zone: None,
            active_los_probe: None,
            active_viewshed_probe: None,
            selected_counts: SelectedCounts::default(),
            selected: SelectedEntities::default(),
        })
    }

    fn handle_set_focus_zone(
        &self,
        req: SetFocusZoneRequest,
    ) -> Result<SetFocusZoneResponse, ProtocolError> {
        if req.clear {
            self.coordinator.set_explicit_focus_zone(None);
            if self.coordinator.is_eden_live() {
                let _ = self.coordinator.call_sqf(
                    "set_focus_zone",
                    json!({ "clear": true }),
                    Duration::from_secs(5),
                );
            }
            return Ok(SetFocusZoneResponse {
                cleared: true,
                focus_zone: None,
            });
        }

        let zone = build_focus_zone_from_params(
            &self.terrain,
            &self.coordinator,
            &req.label,
            req.center_xy,
            req.width_m,
            req.height_m,
            req.angle_deg,
            &req.polygon_xy,
        );
        self.coordinator.set_explicit_focus_zone(Some(zone.clone()));

        if self.coordinator.is_eden_live() {
            let _ = self.coordinator.call_sqf(
                "set_focus_zone",
                json!({
                    "clear": false,
                    "zone": zone,
                    "notify": req.notify
                }),
                Duration::from_secs(5),
            );
        }

        Ok(SetFocusZoneResponse {
            cleared: false,
            focus_zone: Some(zone),
        })
    }

    fn handle_inspect_zone(
        &self,
        req: InspectZoneRequest,
    ) -> Result<InspectZoneResponse, ProtocolError> {
        let zone = if req.center_xy.is_some() || req.polygon_xy.len() >= 3 {
            build_focus_zone_from_params(
                &self.terrain,
                &self.coordinator,
                "inspected_zone",
                req.center_xy,
                req.width_m,
                req.height_m,
                req.angle_deg,
                &req.polygon_xy,
            )
        } else if let Some(ctx) = self.coordinator.latest_context() {
            ctx.effective_zone.unwrap_or_else(|| FocusZone {
                label: "camera_target".into(),
                source: "camera".into(),
                shape: FocusZoneShape::Rectangle,
                center_xy_asl: ctx.camera.look_target_xy_asl,
                width_m: req.width_m.unwrap_or(400.0),
                height_m: req.height_m.unwrap_or(400.0),
                angle_deg: 0.0,
                polygon_xy: Vec::new(),
            })
        } else {
            let (_, wsize, _) = self.terrain.summary();
            let mid = if wsize > 0.0 { wsize * 0.5 } else { 1000.0 };
            FocusZone {
                label: "default_zone".into(),
                source: "fallback".into(),
                shape: FocusZoneShape::Rectangle,
                center_xy_asl: [mid, mid, self.terrain.elev_at(mid, mid)],
                width_m: req.width_m.unwrap_or(400.0),
                height_m: req.height_m.unwrap_or(400.0),
                angle_deg: 0.0,
                polygon_xy: Vec::new(),
            }
        };

        let steps = req.grid_steps.clamp(5, 41);

        if self.coordinator.is_eden_live() {
            if let Ok(val) = self.coordinator.call_sqf(
                "inspect_zone",
                json!({
                    "zone": zone,
                    "grid_steps": steps
                }),
                Duration::from_secs(10),
            ) {
                if let Ok(resp) = serde_json::from_value::<InspectZoneResponse>(val) {
                    return Ok(resp);
                }
            }
        }

        // Offline / cached fallback inspection directly from WorldTerrainStore.
        let cx = zone.center_xy_asl[0];
        let cy = zone.center_xy_asl[1];
        let hw = (zone.width_m * 0.5).max(5.0);
        let hh = (zone.height_m * 0.5).max(5.0);

        let mut min_z = f64::INFINITY;
        let mut max_z = f64::NEG_INFINITY;
        let mut sum_sl = 0.0_f64;
        let mut max_sl = 0.0_f64;
        let mut n_samples = 0_usize;
        let mut surf_counts: BTreeMap<String, usize> = BTreeMap::new();
        let mut elev_rows = Vec::with_capacity(steps);

        for iy in 0..steps {
            let sy = (cy - hh) + (iy as f64 / ((steps - 1) as f64)) * (2.0 * hh);
            let mut row = Vec::with_capacity(steps);
            for ix in 0..steps {
                let sx = (cx - hw) + (ix as f64 / ((steps - 1) as f64)) * (2.0 * hw);
                let z = self.terrain.elev_at(sx, sy);
                row.push(((z * 100.0).round()) / 100.0);
                if point_in_zone(&zone, sx, sy) {
                    min_z = min_z.min(z);
                    max_z = max_z.max(z);
                    let (_, sl) = self.terrain.normal_and_slope(sx, sy);
                    sum_sl += sl;
                    max_sl = max_sl.max(sl);
                    n_samples += 1;
                    let sname = self.terrain.surface_at(sx, sy).name;
                    *surf_counts.entry(sname).or_insert(0) += 1;
                }
            }
            elev_rows.push(row);
        }

        if !min_z.is_finite() {
            min_z = 0.0;
            max_z = 0.0;
        }
        let mut surf_pct = BTreeMap::new();
        let denom = n_samples.max(1) as f64;
        for (k, cnt) in surf_counts {
            surf_pct.insert(k, (((cnt as f64 / denom) * 1000.0).round()) / 10.0);
        }

        let rad = hw.hypot(hh);
        let obs = self.terrain.query_obstacles(cx, cy, rad);
        let mut trees = 0_usize;
        let mut walls = 0_usize;
        let mut total_bpos = 0_usize;
        let mut buildings = Vec::new();
        for o in obs {
            if !point_in_zone(&zone, o.pos_xy_asl[0], o.pos_xy_asl[1]) {
                continue;
            }
            match o.category {
                ObstacleCategory::Tree => trees += 1,
                ObstacleCategory::Wall | ObstacleCategory::Rock => walls += 1,
                ObstacleCategory::Building => {
                    total_bpos += o.enterable_positions;
                    if buildings.len() < 200 {
                        buildings.push(BuildingFootprint {
                            class_name: o.name.clone(),
                            model: String::new(),
                            pos_xy_asl: o.pos_xy_asl,
                            dir_deg: o.yaw_deg,
                            dims_xyz_m: [o.radius_m * 2.0, o.radius_m * 2.0, o.height_m],
                            enterable_positions: o.enterable_positions,
                        });
                    }
                }
                _ => {}
            }
        }

        let roads = self
            .terrain
            .query_roads_bbox(cx - hw, cy - hh, cx + hw, cy + hh);

        Ok(InspectZoneResponse {
            zone,
            min_elev_asl_m: ((min_z * 100.0).round()) / 100.0,
            max_elev_asl_m: ((max_z * 100.0).round()) / 100.0,
            relief_m: (((max_z - min_z) * 100.0).round()) / 100.0,
            mean_slope_deg: (((sum_sl / denom) * 10.0).round()) / 10.0,
            max_slope_deg: ((max_sl * 10.0).round()) / 10.0,
            surface_breakdown_pct: surf_pct,
            tree_count: trees,
            wall_rock_count: walls,
            total_building_positions: total_bpos,
            elevation_grid_rows: elev_rows,
            buildings,
            roads,
            mission_objects: Vec::new(),
            mission_groups: Vec::new(),
            mission_markers: Vec::new(),
        })
    }

    fn handle_apply_ops(&self, req: ApplyOpsRequest) -> Result<ApplyOpsResponse, ProtocolError> {
        // Pre-validate any SpawnLibraryComposition paths against `tbd_3den_tools.db` before calling SQF!
        for op in &req.operations {
            if let EditorMutationOp::SpawnLibraryComposition { path, .. } = op {
                let read = self.db.read(path)?;
                if read.data == "FOLDER" {
                    return Err(ProtocolError::new(
                        ErrorCode::InvalidArguments,
                        format!(
                            "library path '{}' is a folder, not a composition",
                            read.path
                        ),
                    ));
                }
            }
        }
        let val = self.coordinator.call_sqf(
            "apply_ops",
            serde_json::to_value(&req)
                .map_err(|e| ProtocolError::new(ErrorCode::InternalError, e.to_string()))?,
            Duration::from_secs(15),
        )?;
        serde_json::from_value(val)
            .map_err(|e| ProtocolError::new(ErrorCode::InternalError, e.to_string()))
    }
}

impl SubsystemHandler for EditorSubsystemHandler {
    fn namespace(&self) -> &'static str {
        SUBSYSTEM_EDITOR
    }

    fn dispatch(&self, action: &str, params: Value) -> Result<Value, ProtocolError> {
        match action {
            "get_context" => {
                let req: GetContextRequest = parse_params("editor.get_context", params)?;
                to_json_val(self.handle_get_context(req)?)
            }
            "set_focus_zone" => {
                let req: SetFocusZoneRequest = parse_params("editor.set_focus_zone", params)?;
                to_json_val(self.handle_set_focus_zone(req)?)
            }
            "inspect_zone" => {
                let req: InspectZoneRequest = parse_params("editor.inspect_zone", params)?;
                to_json_val(self.handle_inspect_zone(req)?)
            }
            "draw_overlay" => {
                let req: DrawOverlayRequest = parse_params("editor.draw_overlay", params)?;
                let val = self.coordinator.call_sqf(
                    "draw_overlay",
                    serde_json::to_value(&req)
                        .map_err(|e| ProtocolError::new(ErrorCode::InternalError, e.to_string()))?,
                    Duration::from_secs(10),
                )?;
                let parsed: DrawOverlayResponse = serde_json::from_value(val)
                    .map_err(|e| ProtocolError::new(ErrorCode::InternalError, e.to_string()))?;
                to_json_val(parsed)
            }
            "clear_overlay" => {
                let req: ClearOverlayRequest = parse_params("editor.clear_overlay", params)?;
                if req.clear_probes_and_zone {
                    self.coordinator.set_explicit_focus_zone(None);
                }
                let val = self.coordinator.call_sqf(
                    "clear_overlay",
                    serde_json::to_value(&req)
                        .map_err(|e| ProtocolError::new(ErrorCode::InternalError, e.to_string()))?,
                    Duration::from_secs(8),
                )?;
                let parsed: ClearOverlayResponse = serde_json::from_value(val)
                    .map_err(|e| ProtocolError::new(ErrorCode::InternalError, e.to_string()))?;
                to_json_val(parsed)
            }
            "export_swt" => {
                let req: ExportSwtRequest = parse_params("editor.export_swt", params)?;
                to_json_val(execute_export_swt(&self.coordinator, req)?)
            }
            "apply_ops" => {
                let req: ApplyOpsRequest = parse_params("editor.apply_ops", params)?;
                to_json_val(self.handle_apply_ops(req)?)
            }
            other => Err(ProtocolError::new(
                ErrorCode::UnknownAction,
                format!("unknown editor action '{other}'"),
            )),
        }
    }
}

/// Handler for `assets.*` loaded-modset `CfgVehicles` search and physics lookup.
pub struct AssetsSubsystemHandler {
    coordinator: Arc<BridgeCoordinator>,
}

impl AssetsSubsystemHandler {
    /// Creates a new [`AssetsSubsystemHandler`].
    pub fn new(coordinator: Arc<BridgeCoordinator>) -> Self {
        Self { coordinator }
    }
}

impl SubsystemHandler for AssetsSubsystemHandler {
    fn namespace(&self) -> &'static str {
        SUBSYSTEM_ASSETS
    }

    fn dispatch(&self, action: &str, params: Value) -> Result<Value, ProtocolError> {
        match action {
            "search" => {
                let req: AssetsSearchRequest = parse_params("assets.search", params)?;
                let val = self.coordinator.call_sqf(
                    "search_assets",
                    serde_json::to_value(&req)
                        .map_err(|e| ProtocolError::new(ErrorCode::InternalError, e.to_string()))?,
                    Duration::from_secs(12),
                )?;
                let parsed: AssetsSearchResponse = serde_json::from_value(val)
                    .map_err(|e| ProtocolError::new(ErrorCode::InternalError, e.to_string()))?;
                to_json_val(parsed)
            }
            "vehicle_spec" => {
                let req: VehicleSpecRequest = parse_params("assets.vehicle_spec", params)?;
                let spec = resolve_vehicle_spec(&self.coordinator, &req.class_name, None);
                to_json_val(VehicleSpecResponse { spec })
            }
            other => Err(ProtocolError::new(
                ErrorCode::UnknownAction,
                format!("unknown assets action '{other}'"),
            )),
        }
    }
}

/// Scalability boundary handler for `vision.*` viewport framing and visual capture metadata.
pub struct VisionSubsystemHandler {
    coordinator: Arc<BridgeCoordinator>,
}

impl VisionSubsystemHandler {
    /// Creates a new [`VisionSubsystemHandler`].
    pub fn new(coordinator: Arc<BridgeCoordinator>) -> Self {
        Self { coordinator }
    }
}

impl SubsystemHandler for VisionSubsystemHandler {
    fn namespace(&self) -> &'static str {
        SUBSYSTEM_VISION
    }

    fn dispatch(&self, action: &str, params: Value) -> Result<Value, ProtocolError> {
        match action {
            "capture_info" => {
                let req: VisionCaptureInfoRequest = parse_params("vision.capture_info", params)?;
                if let Some(xy) = req.focus_xy {
                    if self.coordinator.is_eden_live() {
                        let _ = self.coordinator.call_sqf(
                            "focus_camera",
                            json!({ "xy": xy, "alt_agl_m": req.alt_agl_m }),
                            Duration::from_secs(5),
                        );
                    }
                }
                let ctx = self.coordinator.latest_context();
                to_json_val(VisionCaptureInfoResponse {
                    viewport_ready: self.coordinator.is_eden_live(),
                    camera: ctx.as_ref().map(|c| c.camera.clone()),
                    focus_zone: ctx.and_then(|c| c.effective_zone),
                })
            }
            other => Err(ProtocolError::new(
                ErrorCode::UnknownAction,
                format!("unknown vision action '{other}'"),
            )),
        }
    }
}

/// Scalability boundary handler for `session.*` scenario preview & playtest control.
pub struct SessionSubsystemHandler {
    coordinator: Arc<BridgeCoordinator>,
    terrain: Arc<WorldTerrainStore>,
    callbacks_check: Box<dyn Fn() -> bool + Send + Sync>,
}

impl SessionSubsystemHandler {
    /// Creates a new [`SessionSubsystemHandler`].
    pub fn new(
        coordinator: Arc<BridgeCoordinator>,
        terrain: Arc<WorldTerrainStore>,
        callbacks_check: impl Fn() -> bool + Send + Sync + 'static,
    ) -> Self {
        Self {
            coordinator,
            terrain,
            callbacks_check: Box::new(callbacks_check),
        }
    }
}

impl SubsystemHandler for SessionSubsystemHandler {
    fn namespace(&self) -> &'static str {
        SUBSYSTEM_SESSION
    }

    fn dispatch(&self, action: &str, params: Value) -> Result<Value, ProtocolError> {
        match action {
            "status" => {
                let _: SessionStatusRequest = parse_params("session.status", params)?;
                let ctx = self.coordinator.latest_context();
                let live = self.coordinator.is_eden_live();
                let mode = match (live, ctx.as_ref()) {
                    (false, None) => SessionMode::Disconnected,
                    (_, Some(c)) if c.is_preview => SessionMode::MissionPreview,
                    (_, Some(c)) if c.is_3den => SessionMode::EdenEditor,
                    (true, _) => SessionMode::MainMenu,
                    (false, Some(_)) => SessionMode::Disconnected,
                };
                let (tw, _, _) = self.terrain.summary();
                let (world_name, mission_name) = match ctx {
                    Some(c) => (
                        if c.world_name.is_empty() {
                            tw
                        } else {
                            c.world_name
                        },
                        c.mission_name,
                    ),
                    None => (tw, String::new()),
                };
                to_json_val(SessionStatusResponse {
                    mode,
                    world_name,
                    mission_name,
                    callback_registered: (self.callbacks_check)(),
                    overlay_play_safeguard_active: self.coordinator.overlay_safeguard_active(),
                })
            }
            "control" => {
                let req: SessionControlRequest = parse_params("session.control", params)?;
                let action_name = match req.action {
                    SessionControlAction::SaveMission => "save_mission",
                    SessionControlAction::StartPreview => "start_preview",
                };
                let _ = self.coordinator.call_sqf(
                    "session_control",
                    json!({ "action": action_name }),
                    Duration::from_secs(10),
                )?;
                to_json_val(SessionControlResponse {
                    dispatched: true,
                    message: format!("dispatched '{action_name}' to 3DEN"),
                })
            }
            other => Err(ProtocolError::new(
                ErrorCode::UnknownAction,
                format!("unknown session action '{other}'"),
            )),
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn build_focus_zone_from_params(
    terrain: &WorldTerrainStore,
    coordinator: &BridgeCoordinator,
    label: &str,
    center_xy: Option<[f64; 2]>,
    width_m: Option<f64>,
    height_m: Option<f64>,
    angle_deg: f64,
    polygon_xy: &[[f64; 2]],
) -> FocusZone {
    if polygon_xy.len() >= 3 {
        let min_x = polygon_xy
            .iter()
            .map(|p| p[0])
            .fold(f64::INFINITY, f64::min);
        let max_x = polygon_xy
            .iter()
            .map(|p| p[0])
            .fold(f64::NEG_INFINITY, f64::max);
        let min_y = polygon_xy
            .iter()
            .map(|p| p[1])
            .fold(f64::INFINITY, f64::min);
        let max_y = polygon_xy
            .iter()
            .map(|p| p[1])
            .fold(f64::NEG_INFINITY, f64::max);
        let cx = 0.5 * (min_x + max_x);
        let cy = 0.5 * (min_y + max_y);
        return FocusZone {
            label: label.to_string(),
            source: "rpc".to_string(),
            shape: FocusZoneShape::Polygon,
            center_xy_asl: [cx, cy, terrain.elev_at(cx, cy)],
            width_m: (max_x - min_x).max(10.0),
            height_m: (max_y - min_y).max(10.0),
            angle_deg: 0.0,
            polygon_xy: polygon_xy.to_vec(),
        };
    }

    let [cx, cy] = center_xy.unwrap_or_else(|| {
        coordinator
            .latest_context()
            .map(|c| {
                [
                    c.camera.look_target_xy_asl[0],
                    c.camera.look_target_xy_asl[1],
                ]
            })
            .unwrap_or([1000.0, 1000.0])
    });
    FocusZone {
        label: label.to_string(),
        source: "rpc".to_string(),
        shape: FocusZoneShape::Rectangle,
        center_xy_asl: [cx, cy, terrain.elev_at(cx, cy)],
        width_m: width_m.unwrap_or(400.0).max(10.0),
        height_m: height_m.unwrap_or(400.0).max(10.0),
        angle_deg,
        polygon_xy: Vec::new(),
    }
}

fn point_in_zone(zone: &FocusZone, x: f64, y: f64) -> bool {
    match zone.shape {
        FocusZoneShape::Polygon if zone.polygon_xy.len() >= 3 => {
            point_in_polygon(x, y, &zone.polygon_xy)
        }
        FocusZoneShape::Ellipse => {
            let (lx, ly) = to_local_rotated(zone, x, y);
            let a = (zone.width_m * 0.5).max(1.0);
            let b = (zone.height_m * 0.5).max(1.0);
            (lx / a).powi(2) + (ly / b).powi(2) <= 1.0
        }
        _ => {
            let (lx, ly) = to_local_rotated(zone, x, y);
            lx.abs() <= zone.width_m * 0.5 && ly.abs() <= zone.height_m * 0.5
        }
    }
}

fn to_local_rotated(zone: &FocusZone, x: f64, y: f64) -> (f64, f64) {
    let dx = x - zone.center_xy_asl[0];
    let dy = y - zone.center_xy_asl[1];
    let rad = zone.angle_deg.to_radians();
    let ca = rad.cos();
    let sa = rad.sin();
    (dx * ca - dy * sa, dx * sa + dy * ca)
}

fn point_in_polygon(x: f64, y: f64, poly: &[[f64; 2]]) -> bool {
    let mut inside = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let (xi, yi) = (poly[i][0], poly[i][1]);
        let (xj, yj) = (poly[j][0], poly[j][1]);
        let intersect =
            ((yi > y) != (yj > y)) && (x < (xj - xi) * (y - yi) / (yj - yi + 1e-12) + xi);
        if intersect {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn parse_params<T: serde::de::DeserializeOwned>(
    method: &str,
    params: Value,
) -> Result<T, ProtocolError> {
    let normalized = if params.is_null() { json!({}) } else { params };
    serde_json::from_value(normalized).map_err(|e| {
        ProtocolError::new(ErrorCode::InvalidArguments, format!("{method} params: {e}"))
    })
}

fn to_json_val<T: serde::Serialize>(val: T) -> Result<Value, ProtocolError> {
    serde_json::to_value(val)
        .map_err(|e| ProtocolError::new(ErrorCode::InternalError, e.to_string()))
}
