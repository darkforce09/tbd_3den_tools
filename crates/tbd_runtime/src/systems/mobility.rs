//! System handling `mobility.*` physics routing, rotary LZ/NOE scanning, race matrix,
//! and meeting-engagement clash point solving.

use crate::resources::WorldResources;
use crate::systems::terrain::{ensure_bbox_loaded, ensure_world_initialized};
use crate::systems::{parse_params, to_json_val};
use serde_json::{Value, json};
use std::time::Duration;
use tbd_mobility::{
    ResolvedForceElement, compute_clash_points, compute_race_matrix, fallback_spec_from_classname,
    find_landing_zones, solve_route_pure,
};
use tbd_protocol::messages::mobility::{
    ClashPointsRequest, FindLzsRequest, ForceElementInput, RaceMatrixRequest, SolveRouteRequest,
    VehiclePhysicsSpec,
};
use tbd_protocol::{ErrorCode, ProtocolError};

/// Dispatches `mobility.*` actions.
pub fn dispatch(
    resources: &WorldResources,
    action: &str,
    params: Value,
) -> Result<Value, ProtocolError> {
    match action {
        "solve_route" => {
            let req: SolveRouteRequest = parse_params("mobility.solve_route", params)?;
            to_json_val(handle_solve_route(resources, req)?)
        }
        "find_lzs" => {
            let req: FindLzsRequest = parse_params("mobility.find_lzs", params)?;
            let _ = ensure_bbox_loaded(
                resources,
                req.target_xy[0] - 800.0,
                req.target_xy[1] - 800.0,
                req.target_xy[0] + 800.0,
                req.target_xy[1] + 800.0,
            );
            let resp = {
                let world = resources.terrain_world.read();
                find_landing_zones(
                    &world,
                    req.target_xy,
                    req.friendly_origin_xy,
                    req.required_clear_radius_m,
                    &req.threat_origins,
                )
            };
            if req.mark_in_eden && resources.bridge_rpc.is_eden_live() {
                let _ = resources.bridge_rpc.call_sqf(
                    "draw_overlay",
                    json!({
                        "clear_existing": false,
                        "markers": [
                            {
                                "x": resp.fast_lz.pos_xy_asl[0],
                                "y": resp.fast_lz.pos_xy_asl[1],
                                "shape": "ICON",
                                "marker_type": "hd_pickup",
                                "color": "ColorGreen",
                                "text": format!("FAST LZ (r={:.0}m)", resp.fast_lz.clear_radius_m),
                                "a": 0.9,
                                "b": 0.9,
                                "angle_deg": 0.0,
                                "alpha": 0.95
                            },
                            {
                                "x": resp.masked_lz.pos_xy_asl[0],
                                "y": resp.masked_lz.pos_xy_asl[1],
                                "shape": "ICON",
                                "marker_type": "hd_pickup",
                                "color": "ColorWEST",
                                "text": format!("MASKED LZ (r={:.0}m)", resp.masked_lz.clear_radius_m),
                                "a": 0.9,
                                "b": 0.9,
                                "angle_deg": 0.0,
                                "alpha": 0.95
                            }
                        ],
                        "polylines": [],
                        "comments": [],
                        "notification": "AI Bridge: Marked Fast & Masked LZs"
                    }),
                    Duration::from_secs(6),
                );
            }
            to_json_val(resp)
        }
        "race_matrix" => {
            let mut req: RaceMatrixRequest = parse_params("mobility.race_matrix", params)?;
            if req.objectives.is_empty() {
                return Err(ProtocolError::new(
                    ErrorCode::InvalidArguments,
                    "race_matrix requires at least one objective",
                ));
            }
            if req.auto_from_3den
                && (req.side_a_forces.is_empty() || req.side_b_forces.is_empty())
                && resources.bridge_rpc.is_eden_live()
                && let Ok(discovered) = resources.bridge_rpc.call_sqf(
                    "discover_forces",
                    json!({}),
                    Duration::from_secs(8),
                )
            {
                if req.side_a_forces.is_empty()
                    && let Some(a) = discovered.get("side_a")
                {
                    req.side_a_forces = serde_json::from_value(a.clone()).unwrap_or_default();
                }
                if req.side_b_forces.is_empty()
                    && let Some(b) = discovered.get("side_b")
                {
                    req.side_b_forces = serde_json::from_value(b.clone()).unwrap_or_default();
                }
            }
            let _ = ensure_world_initialized(resources);
            let side_a = resolve_force_elements(resources, &req.side_a_forces);
            let side_b = resolve_force_elements(resources, &req.side_b_forces);
            let world = resources.terrain_world.read();
            let resp = compute_race_matrix(&world, &side_a, &side_b, &req.objectives)?;
            to_json_val(resp)
        }
        "clash_points" => {
            let req: ClashPointsRequest = parse_params("mobility.clash_points", params)?;
            let ax = req.force_a.start_xy[0];
            let ay = req.force_a.start_xy[1];
            let bx = req.force_b.start_xy[0];
            let by = req.force_b.start_xy[1];
            let min_x = ax.min(bx) - 500.0;
            let min_y = ay.min(by) - 500.0;
            let max_x = ax.max(bx) + 500.0;
            let max_y = ay.max(by) + 500.0;
            if (max_x - min_x) <= 6000.0 && (max_y - min_y) <= 6000.0 {
                let _ = ensure_bbox_loaded(resources, min_x, min_y, max_x, max_y);
            } else {
                let _ = ensure_world_initialized(resources);
            }
            let force_a = resolve_one_force(resources, &req.force_a);
            let force_b = resolve_one_force(resources, &req.force_b);
            let resp = {
                let world = resources.terrain_world.read();
                compute_clash_points(
                    &world,
                    &force_a,
                    &force_b,
                    req.tolerance_s,
                    req.min_separation_m,
                )
            };
            if req.mark_in_eden
                && !resp.clash_points.is_empty()
                && resources.bridge_rpc.is_eden_live()
            {
                let markers: Vec<_> = resp
                    .clash_points
                    .iter()
                    .map(|c| {
                        json!({
                            "x": c.pos_xy_asl[0],
                            "y": c.pos_xy_asl[1],
                            "shape": "ICON",
                            "marker_type": "mil_destroy",
                            "color": "ColorOrange",
                            "text": format!("CLASH {} ({})", c.clash_time_mmss, c.near_landmark),
                            "a": 0.9,
                            "b": 0.9,
                            "angle_deg": 0.0,
                            "alpha": 0.95
                        })
                    })
                    .collect();
                let _ = resources.bridge_rpc.call_sqf(
                    "draw_overlay",
                    json!({
                        "clear_existing": false,
                        "markers": markers,
                        "polylines": [],
                        "comments": [],
                        "notification": format!("AI Bridge: Marked {} predicted clash points", resp.clash_points.len())
                    }),
                    Duration::from_secs(6),
                );
            }
            to_json_val(resp)
        }
        other => Err(ProtocolError::new(
            ErrorCode::UnknownAction,
            format!("unknown mobility action '{other}'"),
        )),
    }
}

/// Resolves a vehicle's [`VehiclePhysicsSpec`] from explicit override, cache, live 3DEN
/// `CfgVehicles` query, or class-name heuristic fallback.
pub fn resolve_vehicle_spec(
    resources: &WorldResources,
    class_name: &str,
    override_spec: Option<&VehiclePhysicsSpec>,
) -> VehiclePhysicsSpec {
    if let Some(spec) = override_spec {
        return spec.clone();
    }
    if let Some(cached) = resources.bridge_rpc.get_cached_vehicle_spec(class_name) {
        return cached;
    }
    if resources.bridge_rpc.is_eden_live()
        && let Ok(val) = resources.bridge_rpc.call_sqf(
            "vehicle_spec",
            json!({ "class_name": class_name }),
            Duration::from_secs(5),
        )
        && let Ok(spec) = serde_json::from_value::<VehiclePhysicsSpec>(val)
    {
        resources.bridge_rpc.cache_vehicle_spec(spec.clone());
        return spec;
    }
    let fallback = fallback_spec_from_classname(class_name);
    resources.bridge_rpc.cache_vehicle_spec(fallback.clone());
    fallback
}

fn handle_solve_route(
    resources: &WorldResources,
    req: SolveRouteRequest,
) -> Result<tbd_protocol::messages::mobility::SolveRouteResponse, ProtocolError> {
    let (resolved_class, start_xy) = resolve_entity_or_start(resources, &req)?;
    let min_x = start_xy[0].min(req.goal_xy[0]) - 600.0;
    let min_y = start_xy[1].min(req.goal_xy[1]) - 600.0;
    let max_x = start_xy[0].max(req.goal_xy[0]) + 600.0;
    let max_y = start_xy[1].max(req.goal_xy[1]) + 600.0;
    if (max_x - min_x) <= 6000.0 && (max_y - min_y) <= 6000.0 {
        let _ = ensure_bbox_loaded(resources, min_x, min_y, max_x, max_y);
    } else {
        let _ = ensure_world_initialized(resources);
    }

    let spec = resolve_vehicle_spec(resources, &resolved_class, req.physics_override.as_ref());
    let out = {
        let world = resources.terrain_world.read();
        solve_route_pure(&world, &spec, start_xy, &req)
    };

    if req.draw_in_eden
        && out.reachable
        && out.points.len() >= 2
        && resources.bridge_rpc.is_eden_live()
    {
        let last_pt = out.points.last().copied().unwrap_or(req.goal_xy);
        let _ = resources.bridge_rpc.call_sqf(
            "draw_overlay",
            json!({
                "clear_existing": false,
                "markers": [],
                "polylines": [{
                    "points": out.points,
                    "color": req.draw_color,
                    "alpha": 0.94
                }],
                "comments": [{
                    "x": last_pt[0],
                    "y": last_pt[1],
                    "z_agl_m": 6.0,
                    "text": format!("{} -> {}", spec.class_name, out.lead_boots_mmss)
                }],
                "notification": format!("AI Bridge: {} ETA {}", spec.class_name, out.lead_boots_mmss)
            }),
            Duration::from_secs(6),
        );
    }

    Ok(out)
}

fn resolve_force_elements(
    resources: &WorldResources,
    inputs: &[ForceElementInput],
) -> Vec<ResolvedForceElement> {
    inputs
        .iter()
        .map(|f| resolve_one_force(resources, f))
        .collect()
}

fn resolve_one_force(
    resources: &WorldResources,
    input: &ForceElementInput,
) -> ResolvedForceElement {
    ResolvedForceElement {
        label: input.label.clone(),
        start_xy: input.start_xy,
        spec: resolve_vehicle_spec(
            resources,
            &input.class_name,
            input.physics_override.as_ref(),
        ),
    }
}

fn resolve_entity_or_start(
    resources: &WorldResources,
    req: &SolveRouteRequest,
) -> Result<(String, [f64; 2]), ProtocolError> {
    if let Some(xy) = req.start_xy {
        return Ok((req.class_name.clone(), xy));
    }
    if let Some(eid) = req.entity_id {
        if let Some(ctx) = resources.bridge_rpc.latest_context()
            && let Some(obj) = ctx.selected.objects.iter().find(|o| o.id == eid)
        {
            let cls = if req.class_name.is_empty() {
                obj.class_name.clone()
            } else {
                req.class_name.clone()
            };
            return Ok((cls, [obj.pos_xy_asl[0], obj.pos_xy_asl[1]]));
        }
        if resources.bridge_rpc.is_eden_live() {
            let val = resources.bridge_rpc.call_sqf(
                "entity_info",
                json!({ "id": eid }),
                Duration::from_secs(5),
            )?;
            let cls = if req.class_name.is_empty() {
                val.get("class_name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("B_MRAP_01_F")
                    .to_string()
            } else {
                req.class_name.clone()
            };
            if let Some(pos) = val.get("pos_xy_asl").and_then(|v| v.as_array())
                && pos.len() >= 2
            {
                return Ok((
                    cls,
                    [
                        pos[0].as_f64().unwrap_or(0.0),
                        pos[1].as_f64().unwrap_or(0.0),
                    ],
                ));
            }
        }
    }

    Err(ProtocolError::new(
        ErrorCode::InvalidArguments,
        "solve_route requires either 'start_xy' or a valid live 3DEN 'entity_id'",
    ))
}
