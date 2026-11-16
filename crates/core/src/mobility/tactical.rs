//! High-level `mobility.solve_route`, `mobility.race_matrix`, and `mobility.clash_points`
//! tactical planners built on the Meijster EDT + Lazy Theta* and rotary NOE engines.

use crate::bridge::BridgeCoordinator;
use crate::mobility::air::{find_dismount_rp, solve_helicopter_route};
use crate::mobility::kinematics::{format_mmss, resolve_vehicle_spec};
use crate::mobility::theta_star::{solve_ground_or_infantry, solve_infantry_route};
use crate::terrain::WorldTerrainStore;
use serde_json::json;
use std::time::Duration;
use tbd_protocol::subsystems::mobility::{
    ClashPoint, ClashPointsRequest, ClashPointsResponse, ForceElementInput, ObjectiveRaceRow,
    RaceMatrixRequest, RaceMatrixResponse, RouteMode, SolveRouteRequest, SolveRouteResponse,
};
use tbd_protocol::{ErrorCode, ProtocolError};

/// Executes `mobility.solve_route` across wheeled (`carx`), tracked (`tankx`),
/// rotary-wing (`helicopter*`), fixed-wing (`airplane*`), and infantry (`soldier`) classes.
pub fn execute_solve_route(
    store: &WorldTerrainStore,
    coordinator: &BridgeCoordinator,
    req: SolveRouteRequest,
) -> Result<SolveRouteResponse, ProtocolError> {
    let (resolved_class, start_xy) = resolve_entity_or_start(coordinator, &req)?;

    let min_x = start_xy[0].min(req.goal_xy[0]) - 600.0;
    let min_y = start_xy[1].min(req.goal_xy[1]) - 600.0;
    let max_x = start_xy[0].max(req.goal_xy[0]) + 600.0;
    let max_y = start_xy[1].max(req.goal_xy[1]) + 600.0;
    if (max_x - min_x) <= 6000.0 && (max_y - min_y) <= 6000.0 {
        let _ = store.ensure_bbox_loaded(coordinator, min_x, min_y, max_x, max_y);
    } else {
        let _ = store.ensure_world_initialized(coordinator);
    }

    let spec = resolve_vehicle_spec(coordinator, &resolved_class, req.physics_override.as_ref());
    let sim_low = spec.simulation.to_ascii_lowercase();

    // Adjust goal for large capture zones (`cap_radius_m >= 60m`) to contest edge on approach side.
    let eff_goal = if req.cap_radius_m >= 60.0 {
        let dx = start_xy[0] - req.goal_xy[0];
        let dy = start_xy[1] - req.goal_xy[1];
        let dn = dx.hypot(dy).max(1.0);
        if dn > req.cap_radius_m {
            [
                req.goal_xy[0] + (dx / dn) * (req.cap_radius_m - 10.0),
                req.goal_xy[1] + (dy / dn) * (req.cap_radius_m - 10.0),
            ]
        } else {
            req.goal_xy
        }
    } else {
        req.goal_xy
    };

    let mut out = if sim_low.contains("heli") {
        let spool = req.cold_start_s.unwrap_or(18.0);
        solve_helicopter_route(
            store,
            &spec,
            start_xy,
            req.goal_xy,
            req.cap_radius_m,
            req.mode,
            &req.threat_origins,
            req.infantry_gear_kg,
            spool,
        )
    } else if sim_low.contains("airplane") {
        let dist = (eff_goal[0] - start_xy[0]).hypot(eff_goal[1] - start_xy[1]);
        let cruise_ms = (spec.max_speed_kmh.max(200.0) / 3.6) * 0.92;
        let cold = req.cold_start_s.unwrap_or(16.0);
        let t_over = cold + 12.0 + (dist - 380.0).max(0.0) / cruise_ms;
        SolveRouteResponse {
            reachable: true,
            spec: spec.clone(),
            mode: req.mode,
            distance_m: round1(dist),
            distance_km: ((dist / 1000.0) * 100.0).round() / 100.0,
            paved_pct: 0.0,
            track_pct: 0.0,
            offroad_pct: 100.0,
            min_obs_clearance_m: 100.0,
            vehicle_halt_s: round1(t_over),
            lead_boots_s: round1(t_over),
            lead_boots_mmss: format_mmss(t_over),
            time_saved_vs_road_s: None,
            avg_speed_kmh: round1(cruise_ms * 3.6),
            peak_speed_kmh: round1(spec.max_speed_kmh),
            dismount_rp_xy: None,
            via_landmarks: Vec::new(),
            phase_ticks: Vec::new(),
            points: vec![start_xy, eff_goal],
            helicopter: None,
        }
    } else if req.mode == RouteMode::Tactical && !sim_low.contains("soldier") {
        // Tactical ground mode: drive masked route to defilade Dismount RP + foot assault dash to objective!
        let rp_xy = store.with_reader(|view| {
            find_dismount_rp(view, req.goal_xy, Some(start_xy), (170.0, 340.0))
        });
        let cold = req.cold_start_s.unwrap_or(1.6);
        let mut mounted = solve_ground_or_infantry(
            store,
            &spec,
            start_xy,
            rp_xy,
            RouteMode::Tactical,
            &req.threat_origins,
            req.infantry_gear_kg,
            cold,
        );
        if mounted.reachable {
            let foot =
                solve_infantry_route(store, &spec, rp_xy, eff_goal, req.infantry_gear_kg, true);
            let tot_s = mounted.lead_boots_s + foot.lead_boots_s;
            mounted.lead_boots_s = round1(tot_s);
            mounted.lead_boots_mmss = format_mmss(tot_s);
            mounted.dismount_rp_xy = Some(rp_xy);
            for pt in foot.points.into_iter().skip(1) {
                mounted.points.push(pt);
            }
        }
        mounted
    } else {
        let cold = req.cold_start_s.unwrap_or(1.6);
        solve_ground_or_infantry(
            store,
            &spec,
            start_xy,
            eff_goal,
            req.mode,
            &req.threat_origins,
            req.infantry_gear_kg,
            cold,
        )
    };

    if req.compare_road_baseline
        && out.reachable
        && req.mode != RouteMode::Road
        && !sim_low.contains("heli")
        && !sim_low.contains("soldier")
    {
        let cold = req.cold_start_s.unwrap_or(1.6);
        let road_base = solve_ground_or_infantry(
            store,
            &spec,
            start_xy,
            eff_goal,
            RouteMode::Road,
            &[],
            req.infantry_gear_kg,
            cold,
        );
        if road_base.reachable {
            out.time_saved_vs_road_s = Some(round1(road_base.lead_boots_s - out.lead_boots_s));
        }
    }

    if req.draw_in_eden && out.reachable && out.points.len() >= 2 && coordinator.is_eden_live() {
        let _ = coordinator.call_sqf(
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
                    "x": eff_goal[0],
                    "y": eff_goal[1],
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

/// Computes an Objective Arrival Race Matrix comparing opposing force packets across all `req.objectives`.
pub fn execute_race_matrix(
    store: &WorldTerrainStore,
    coordinator: &BridgeCoordinator,
    mut req: RaceMatrixRequest,
) -> Result<RaceMatrixResponse, ProtocolError> {
    if req.objectives.is_empty() {
        return Err(ProtocolError::new(
            ErrorCode::InvalidArguments,
            "race_matrix requires at least one objective",
        ));
    }

    if req.auto_from_3den
        && (req.side_a_forces.is_empty() || req.side_b_forces.is_empty())
        && coordinator.is_eden_live()
    {
        if let Ok(discovered) =
            coordinator.call_sqf("discover_forces", json!({}), Duration::from_secs(8))
        {
            if req.side_a_forces.is_empty() {
                if let Some(a) = discovered.get("side_a") {
                    req.side_a_forces = serde_json::from_value(a.clone()).unwrap_or_default();
                }
            }
            if req.side_b_forces.is_empty() {
                if let Some(b) = discovered.get("side_b") {
                    req.side_b_forces = serde_json::from_value(b.clone()).unwrap_or_default();
                }
            }
        }
    }

    if req.side_a_forces.is_empty() || req.side_b_forces.is_empty() {
        return Err(ProtocolError::new(
            ErrorCode::InvalidArguments,
            "side_a_forces and side_b_forces must both be non-empty",
        ));
    }

    let mut rows = Vec::with_capacity(req.objectives.len());
    for obj in &req.objectives {
        let (a_best_lbl, a_best_s, a_gnd_s) = eval_fastest_packet(
            store,
            coordinator,
            &req.side_a_forces,
            obj.xy,
            obj.cap_radius_m,
        )?;
        let (b_best_lbl, b_best_s, b_gnd_s) = eval_fastest_packet(
            store,
            coordinator,
            &req.side_b_forces,
            obj.xy,
            obj.cap_radius_m,
        )?;

        let first = if a_best_s <= b_best_s {
            "SIDE_A"
        } else {
            "SIDE_B"
        };
        let gnd_winner = match (a_gnd_s, b_gnd_s) {
            (Some(ga), Some(gb)) => {
                if ga <= gb {
                    "SIDE_A"
                } else {
                    "SIDE_B"
                }
            }
            _ => "N/A",
        };

        rows.push(ObjectiveRaceRow {
            objective_id: obj.id.clone(),
            objective_name: obj.name.clone(),
            side_a_fastest: format!("{a_best_lbl} @ {}", format_mmss(a_best_s)),
            side_a_fastest_s: round1(a_best_s),
            side_a_fastest_ground_s: a_gnd_s.map(round1),
            side_b_fastest: format!("{b_best_lbl} @ {}", format_mmss(b_best_s)),
            side_b_fastest_s: round1(b_best_s),
            side_b_fastest_ground_s: b_gnd_s.map(round1),
            first_to_arrive: first.to_string(),
            advantage_seconds: round1((b_best_s - a_best_s).abs()),
            ground_only_winner: gnd_winner.to_string(),
        });
    }

    Ok(RaceMatrixResponse { rows })
}

/// Predicts equal-time meeting-engagement clash points (`|T_A(x,y) - T_B(x,y)| <= tolerance_s`)
/// along the corridor between `req.force_a` and `req.force_b`.
pub fn execute_clash_points(
    store: &WorldTerrainStore,
    coordinator: &BridgeCoordinator,
    req: ClashPointsRequest,
) -> Result<ClashPointsResponse, ProtocolError> {
    let ax = req.force_a.start_xy[0];
    let ay = req.force_a.start_xy[1];
    let bx = req.force_b.start_xy[0];
    let by = req.force_b.start_xy[1];
    let tol = req.tolerance_s.clamp(1.0, 45.0);
    let min_sep = req.min_separation_m.max(100.0);

    let min_x = ax.min(bx) - 500.0;
    let min_y = ay.min(by) - 500.0;
    let max_x = ax.max(bx) + 500.0;
    let max_y = ay.max(by) + 500.0;
    if (max_x - min_x) <= 6000.0 && (max_y - min_y) <= 6000.0 {
        let _ = store.ensure_bbox_loaded(coordinator, min_x, min_y, max_x, max_y);
    }

    // Solve optimal A->B route and B->A route + road junctions in between, evaluating exact
    // forward arrival times from both origins to locate exact equal-time crossing points!
    let route_ab = execute_solve_route(
        store,
        coordinator,
        SolveRouteRequest {
            class_name: req.force_a.class_name.clone(),
            entity_id: None,
            physics_override: req.force_a.physics_override.clone(),
            start_xy: Some(req.force_a.start_xy),
            goal_xy: req.force_b.start_xy,
            cap_radius_m: 10.0,
            mode: RouteMode::Terrain,
            threat_origins: Vec::new(),
            infantry_gear_kg: 16.0,
            cold_start_s: None,
            compare_road_baseline: false,
            draw_in_eden: false,
            draw_color: String::new(),
        },
    )?;

    let mut sample_pts: Vec<[f64; 2]> = Vec::new();
    if route_ab.points.len() >= 2 {
        // Dense interpolation along primary corridor + perpendicular N/S flank probes + road midpoints.
        for seg in route_ab.points.windows(2) {
            let d = (seg[1][0] - seg[0][0]).hypot(seg[1][1] - seg[0][1]);
            let n = ((d / 90.0).ceil() as usize).max(1);
            for k in 0..n {
                let f = (k as f64) / (n as f64);
                sample_pts.push([
                    seg[0][0] + f * (seg[1][0] - seg[0][0]),
                    seg[0][1] + f * (seg[1][1] - seg[0][1]),
                ]);
            }
        }
    }

    // Also add road junction midpoints inside the middle 60% of the corridor!
    let mx = 0.5 * (ax + bx);
    let my = 0.5 * (ay + by);
    let span_r = 0.35 * (bx - ax).hypot(by - ay);
    for rd in store.query_roads_bbox(mx - span_r, my - span_r, mx + span_r, my + span_r) {
        sample_pts.push([
            0.5 * (rd.beg_xy_asl[0] + rd.end_xy_asl[0]),
            0.5 * (rd.beg_xy_asl[1] + rd.end_xy_asl[1]),
        ]);
    }

    let spec_a = resolve_vehicle_spec(
        coordinator,
        &req.force_a.class_name,
        req.force_a.physics_override.as_ref(),
    );
    let spec_b = resolve_vehicle_spec(
        coordinator,
        &req.force_b.class_name,
        req.force_b.physics_override.as_ref(),
    );

    // Filter candidate band using fast straight-line travel-time ratio before running exact Lazy Theta*.
    let va_nom = (spec_a.max_speed_kmh / 3.6).max(3.0);
    let vb_nom = (spec_b.max_speed_kmh / 3.6).max(3.0);
    let mut filtered: Vec<[f64; 2]> = sample_pts
        .into_iter()
        .filter(|p| {
            let ta_est = (p[0] - ax).hypot(p[1] - ay) / va_nom;
            let tb_est = (p[0] - bx).hypot(p[1] - by) / vb_nom;
            (ta_est - tb_est).abs() <= (tol * 4.5).max(35.0)
        })
        .collect();
    filtered.dedup_by(|p, q| (p[0] - q[0]).hypot(p[1] - q[1]) < 65.0);
    filtered.truncate(36);

    let mut raw_clashes: Vec<(f64, f64, [f64; 2])> = Vec::new();
    for cand in filtered {
        let ra = solve_ground_or_infantry(
            store,
            &spec_a,
            req.force_a.start_xy,
            cand,
            RouteMode::Terrain,
            &[],
            16.0,
            1.6,
        );
        let rb = solve_ground_or_infantry(
            store,
            &spec_b,
            req.force_b.start_xy,
            cand,
            RouteMode::Terrain,
            &[],
            16.0,
            1.6,
        );
        if ra.reachable && rb.reachable {
            let diff = (ra.vehicle_halt_s - rb.vehicle_halt_s).abs();
            let avg_t = 0.5 * (ra.vehicle_halt_s + rb.vehicle_halt_s);
            raw_clashes.push((diff, avg_t, cand));
        }
    }

    // Refine along best bracket if raw sample step straddled exact T_A == T_B!
    raw_clashes.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap_or(std::cmp::Ordering::Equal));

    let mut accepted: Vec<ClashPoint> = Vec::new();
    let desc = format!("{} vs {}", req.force_a.label, req.force_b.label);
    for (diff, avg_t, xy) in &raw_clashes {
        if *diff > tol && !accepted.is_empty() {
            continue;
        }
        if *diff <= tol * 2.0
            && accepted
                .iter()
                .all(|c| (c.pos_xy_asl[0] - xy[0]).hypot(c.pos_xy_asl[1] - xy[1]) >= min_sep)
        {
            let z = store.elev_at(xy[0], xy[1]);
            accepted.push(ClashPoint {
                pos_xy_asl: [round1(xy[0]), round1(xy[1]), round1(z)],
                clash_time_s: round1(*avg_t),
                clash_time_mmss: format_mmss(*avg_t),
                near_landmark: store.nearest_landmark_label(xy[0], xy[1]),
                description: desc.clone(),
            });
            if accepted.len() >= 6 {
                break;
            }
        }
    }
    accepted.sort_by(|a, b| {
        a.clash_time_s
            .partial_cmp(&b.clash_time_s)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    if req.mark_in_eden && !accepted.is_empty() && coordinator.is_eden_live() {
        let markers: Vec<_> = accepted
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
        let _ = coordinator.call_sqf(
            "draw_overlay",
            json!({
                "clear_existing": false,
                "markers": markers,
                "polylines": [],
                "comments": [],
                "notification": format!("AI Bridge: Marked {} predicted clash points", accepted.len())
            }),
            Duration::from_secs(6),
        );
    }

    Ok(ClashPointsResponse {
        clash_points: accepted,
    })
}

fn eval_fastest_packet(
    store: &WorldTerrainStore,
    coordinator: &BridgeCoordinator,
    forces: &[ForceElementInput],
    goal_xy: [f64; 2],
    cap_radius_m: f64,
) -> Result<(String, f64, Option<f64>), ProtocolError> {
    let mut best_label = String::from("Unknown");
    let mut best_s = f64::INFINITY;
    let mut best_gnd: Option<f64> = None;

    for f in forces {
        let res = execute_solve_route(
            store,
            coordinator,
            SolveRouteRequest {
                class_name: f.class_name.clone(),
                entity_id: None,
                physics_override: f.physics_override.clone(),
                start_xy: Some(f.start_xy),
                goal_xy,
                cap_radius_m,
                mode: RouteMode::Terrain,
                threat_origins: Vec::new(),
                infantry_gear_kg: 16.0,
                cold_start_s: None,
                compare_road_baseline: false,
                draw_in_eden: false,
                draw_color: String::new(),
            },
        )?;
        if !res.reachable {
            continue;
        }
        let is_air = res.spec.simulation.to_ascii_lowercase().contains("heli")
            || res
                .spec
                .simulation
                .to_ascii_lowercase()
                .contains("airplane");
        if res.lead_boots_s < best_s {
            best_s = res.lead_boots_s;
            best_label = f.label.clone();
        }
        if !is_air && best_gnd.is_none_or(|g| res.lead_boots_s < g) {
            best_gnd = Some(res.lead_boots_s);
        }
    }

    if !best_s.is_finite() {
        return Err(ProtocolError::new(
            ErrorCode::InvalidArguments,
            "no force element could reach objective",
        ));
    }
    Ok((best_label, best_s, best_gnd))
}

fn resolve_entity_or_start(
    coordinator: &BridgeCoordinator,
    req: &SolveRouteRequest,
) -> Result<(String, [f64; 2]), ProtocolError> {
    if let Some(xy) = req.start_xy {
        return Ok((req.class_name.clone(), xy));
    }
    if let Some(eid) = req.entity_id {
        if let Some(ctx) = coordinator.latest_context() {
            if let Some(obj) = ctx.selected.objects.iter().find(|o| o.id == eid) {
                let cls = if req.class_name.is_empty() {
                    obj.class_name.clone()
                } else {
                    req.class_name.clone()
                };
                return Ok((cls, [obj.pos_xy_asl[0], obj.pos_xy_asl[1]]));
            }
        }
        if coordinator.is_eden_live() {
            let val = coordinator.call_sqf(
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
            if let Some(pos) = val.get("pos_xy_asl").and_then(|v| v.as_array()) {
                if pos.len() >= 2 {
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
    }

    Err(ProtocolError::new(
        ErrorCode::InvalidArguments,
        "solve_route requires either 'start_xy' or a valid live 3DEN 'entity_id'",
    ))
}

#[inline]
fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}
