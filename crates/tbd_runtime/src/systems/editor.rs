//! System handling `editor.*` live 3DEN context, focus zones, terrain inspection,
//! overlay rendering, Sweet Markers export, and validated entity mutation batches.

use crate::resources::WorldResources;
use crate::systems::{parse_params, to_json_val};
use serde_json::{Value, json};
use std::time::Duration;
use tbd_protocol::messages::editor::{
    ApplyOpsRequest, ApplyOpsResponse, CameraSnapshot, ClearOverlayRequest, ClearOverlayResponse,
    DrawOverlayRequest, DrawOverlayResponse, EditorContextSnapshot, EditorMutationOp,
    ExportSwtRequest, ExportSwtResponse, FocusZone, FocusZoneShape, GetContextRequest,
    InspectZoneRequest, InspectZoneResponse, SelectedCounts, SelectedEntities, SetFocusZoneRequest,
    SetFocusZoneResponse,
};
use tbd_protocol::{ErrorCode, ProtocolError};
use tbd_sweet_markers::{SweetMarkerTables, compile_sweet_markers, default_vanilla_marker_tables};
use tbd_terrain::{build_focus_zone, inspect_zone_offline};

/// Dispatches `editor.*` requests.
pub fn dispatch(
    resources: &WorldResources,
    action: &str,
    params: Value,
) -> Result<Value, ProtocolError> {
    match action {
        "get_context" => {
            let req: GetContextRequest = parse_params("editor.get_context", params)?;
            to_json_val(handle_get_context(resources, req))
        }
        "set_focus_zone" => {
            let req: SetFocusZoneRequest = parse_params("editor.set_focus_zone", params)?;
            to_json_val(handle_set_focus_zone(resources, req))
        }
        "inspect_zone" => {
            let req: InspectZoneRequest = parse_params("editor.inspect_zone", params)?;
            to_json_val(handle_inspect_zone(resources, req))
        }
        "draw_overlay" => {
            let req: DrawOverlayRequest = parse_params("editor.draw_overlay", params)?;
            let val = resources.bridge_rpc.call_sqf(
                "draw_overlay",
                to_json_val(&req)?,
                Duration::from_secs(10),
            )?;
            let parsed: DrawOverlayResponse = serde_json::from_value(val)
                .map_err(|e| ProtocolError::new(ErrorCode::InternalError, e.to_string()))?;
            to_json_val(parsed)
        }
        "clear_overlay" => {
            let req: ClearOverlayRequest = parse_params("editor.clear_overlay", params)?;
            if req.clear_probes_and_zone {
                resources.bridge_rpc.set_explicit_focus_zone(None);
            }
            let val = resources.bridge_rpc.call_sqf(
                "clear_overlay",
                to_json_val(&req)?,
                Duration::from_secs(8),
            )?;
            let parsed: ClearOverlayResponse = serde_json::from_value(val)
                .map_err(|e| ProtocolError::new(ErrorCode::InternalError, e.to_string()))?;
            to_json_val(parsed)
        }
        "export_swt" => {
            let req: ExportSwtRequest = parse_params("editor.export_swt", params)?;
            to_json_val(handle_export_swt(resources, req)?)
        }
        "apply_ops" => {
            let req: ApplyOpsRequest = parse_params("editor.apply_ops", params)?;
            to_json_val(handle_apply_ops(resources, req)?)
        }
        other => Err(ProtocolError::new(
            ErrorCode::UnknownAction,
            format!("unknown editor action '{other}'"),
        )),
    }
}

fn handle_get_context(resources: &WorldResources, req: GetContextRequest) -> EditorContextSnapshot {
    if req.refresh
        && resources.bridge_rpc.is_eden_live()
        && let Ok(val) =
            resources
                .bridge_rpc
                .call_sqf("get_context", json!({}), Duration::from_secs(5))
        && let Ok(snap) = serde_json::from_value::<EditorContextSnapshot>(val)
    {
        resources.bridge_rpc.push_context(snap.clone());
        return snap;
    }
    if let Some(ctx) = resources.bridge_rpc.latest_context() {
        return ctx;
    }
    let (wname, wsize, _) = resources.terrain_world.read().summary();
    EditorContextSnapshot {
        is_3den: false,
        is_preview: false,
        world_name: wname,
        world_size_m: wsize,
        mission_name: String::new(),
        tick_time: 0.0,
        is_server: false,
        is_dedicated: false,
        is_multiplayer: false,
        has_interface: false,
        client_owner: 0,
        mission_time: 0.0,
        active_display_idds: Vec::new(),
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
    }
}

fn handle_set_focus_zone(
    resources: &WorldResources,
    req: SetFocusZoneRequest,
) -> SetFocusZoneResponse {
    if req.clear {
        resources.bridge_rpc.set_explicit_focus_zone(None);
        if resources.bridge_rpc.is_eden_live() {
            let _ = resources.bridge_rpc.call_sqf(
                "set_focus_zone",
                json!({ "clear": true }),
                Duration::from_secs(5),
            );
        }
        return SetFocusZoneResponse {
            cleared: true,
            focus_zone: None,
        };
    }

    let default_center = default_focus_center(resources);
    let zone = {
        let world = resources.terrain_world.read();
        build_focus_zone(
            &world,
            &req.label,
            req.center_xy,
            default_center,
            req.width_m,
            req.height_m,
            req.angle_deg,
            &req.polygon_xy,
        )
    };
    resources
        .bridge_rpc
        .set_explicit_focus_zone(Some(zone.clone()));

    if resources.bridge_rpc.is_eden_live() {
        let _ = resources.bridge_rpc.call_sqf(
            "set_focus_zone",
            json!({
                "clear": false,
                "zone": zone,
                "notify": req.notify
            }),
            Duration::from_secs(5),
        );
    }

    SetFocusZoneResponse {
        cleared: false,
        focus_zone: Some(zone),
    }
}

fn handle_inspect_zone(resources: &WorldResources, req: InspectZoneRequest) -> InspectZoneResponse {
    let zone = if req.center_xy.is_some() || req.polygon_xy.len() >= 3 {
        let default_center = default_focus_center(resources);
        let world = resources.terrain_world.read();
        build_focus_zone(
            &world,
            "inspected_zone",
            req.center_xy,
            default_center,
            req.width_m,
            req.height_m,
            req.angle_deg,
            &req.polygon_xy,
        )
    } else if let Some(ctx) = resources.bridge_rpc.latest_context() {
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
        let world = resources.terrain_world.read();
        let (_, wsize, _) = world.summary();
        let mid = if wsize > 0.0 { wsize * 0.5 } else { 1000.0 };
        FocusZone {
            label: "default_zone".into(),
            source: "fallback".into(),
            shape: FocusZoneShape::Rectangle,
            center_xy_asl: [mid, mid, world.elev_at(mid, mid)],
            width_m: req.width_m.unwrap_or(400.0),
            height_m: req.height_m.unwrap_or(400.0),
            angle_deg: 0.0,
            polygon_xy: Vec::new(),
        }
    };

    let steps = req.grid_steps.clamp(5, 41);
    if resources.bridge_rpc.is_eden_live()
        && let Ok(val) = resources.bridge_rpc.call_sqf(
            "inspect_zone",
            json!({ "zone": zone, "grid_steps": steps }),
            Duration::from_secs(10),
        )
        && let Ok(resp) = serde_json::from_value::<InspectZoneResponse>(val)
    {
        return resp;
    }

    let world = resources.terrain_world.read();
    inspect_zone_offline(&world, zone, steps)
}

fn handle_export_swt(
    resources: &WorldResources,
    mut req: ExportSwtRequest,
) -> Result<ExportSwtResponse, ProtocolError> {
    let tables = resolve_modset_swt_tables(resources, &req);

    if req.auto_orbat_from_3den
        && req.orbat.is_empty()
        && resources.bridge_rpc.is_eden_live()
        && let Ok(val) = resources.bridge_rpc.call_sqf(
            "discover_orbat",
            json!({ "side_filter": req.side_filter }),
            Duration::from_secs(8),
        )
        && let Some(arr) = val.get("orbat")
    {
        req.orbat = serde_json::from_value(arr.clone()).unwrap_or_default();
    }

    let copy_flag = req.copy_to_clipboard;
    let draw_flag = req.draw_in_eden;
    let mut compiled = compile_sweet_markers(&tables, req)?;

    if copy_flag
        && resources.bridge_rpc.is_eden_live()
        && resources
            .bridge_rpc
            .call_sqf(
                "copy_clipboard",
                json!({ "text": compiled.response.swt_clipboard_string }),
                Duration::from_secs(5),
            )
            .is_ok()
    {
        compiled.response.copied_to_arma_clipboard = true;
    }

    if draw_flag && resources.bridge_rpc.is_eden_live() {
        let _ = resources.bridge_rpc.call_sqf(
            "draw_overlay",
            json!({
                "clear_existing": true,
                "markers": compiled.eden_markers,
                "polylines": compiled.eden_polylines,
                "comments": compiled.eden_comments,
                "notification": format!("AI Bridge: Projected SWT Plan ({} items)", compiled.response.marker_count)
            }),
            Duration::from_secs(8),
        );
    }

    Ok(compiled.response)
}

fn handle_apply_ops(
    resources: &WorldResources,
    req: ApplyOpsRequest,
) -> Result<ApplyOpsResponse, ProtocolError> {
    for op in &req.operations {
        if let EditorMutationOp::SpawnLibraryComposition { path, .. } = op {
            let read = resources.composition_store.read(path)?;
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
    let val =
        resources
            .bridge_rpc
            .call_sqf("apply_ops", to_json_val(&req)?, Duration::from_secs(15))?;
    serde_json::from_value(val)
        .map_err(|e| ProtocolError::new(ErrorCode::InternalError, e.to_string()))
}

fn resolve_modset_swt_tables(
    resources: &WorldResources,
    req: &ExportSwtRequest,
) -> SweetMarkerTables {
    if !req.marker_colors_override.is_empty() && !req.marker_types_override.is_empty() {
        return SweetMarkerTables {
            colors: req.marker_colors_override.clone(),
            markers: req.marker_types_override.clone(),
        };
    }
    if let Some(cached) = resources.bridge_rpc.get_cached_swt_tables() {
        return cached;
    }
    if resources.bridge_rpc.is_eden_live()
        && let Ok(val) =
            resources
                .bridge_rpc
                .call_sqf("swt_tables", json!({}), Duration::from_secs(6))
    {
        let colors: Vec<String> = val
            .get("colors")
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_default();
        let markers: Vec<String> = val
            .get("markers")
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_default();
        if !colors.is_empty() && !markers.is_empty() {
            let tables = SweetMarkerTables { colors, markers };
            resources.bridge_rpc.cache_swt_tables(tables.clone());
            return tables;
        }
    }
    default_vanilla_marker_tables()
}

fn default_focus_center(resources: &WorldResources) -> [f64; 2] {
    resources
        .bridge_rpc
        .latest_context()
        .map(|c| {
            [
                c.camera.look_target_xy_asl[0],
                c.camera.look_target_xy_asl[1],
            ]
        })
        .unwrap_or([1000.0, 1000.0])
}
