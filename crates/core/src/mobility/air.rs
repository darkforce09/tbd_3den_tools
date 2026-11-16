//! Rotor-clear helicopter landing zone (`fast_lz`, `masked_lz`) scanner, concealed
//! ground dismount rally point (`dismount_rp`) finder, terrain-masked NOE valley corridor,
//! and multi-wave rotary shuttle schedule solver.

use crate::bridge::BridgeCoordinator;
use crate::mobility::kinematics::format_mmss;
use crate::mobility::theta_star::solve_infantry_route;
use crate::terrain::{raycast_3d_view, TerrainReadView, WorldTerrainStore};
use serde_json::json;
use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::time::Duration;
use tbd_protocol::subsystems::mobility::{
    FindLzsRequest, FindLzsResponse, HelicopterMissionDetails, LandingZoneCandidate, RouteMode,
    SolveRouteResponse, VehiclePhysicsSpec,
};
use tbd_protocol::subsystems::terrain::ObstacleCategory;
use tbd_protocol::ProtocolError;

/// Finds rotor-clear `fast_lz`, LOS-masked `masked_lz`, and ground `dismount_rp` around `req.target_xy`.
pub fn execute_find_lzs(
    store: &WorldTerrainStore,
    coordinator: &BridgeCoordinator,
    req: FindLzsRequest,
) -> Result<FindLzsResponse, ProtocolError> {
    let tx = req.target_xy[0];
    let ty = req.target_xy[1];
    let _ = store.ensure_bbox_loaded(coordinator, tx - 850.0, ty - 850.0, tx + 850.0, ty + 850.0);

    let req_r = if !req.helicopter_class.trim().is_empty() {
        let spec = crate::mobility::kinematics::resolve_vehicle_spec(
            coordinator,
            &req.helicopter_class,
            None,
        );
        if spec.rotor_radius_m > 3.0 {
            (spec.rotor_radius_m * 2.2 + 4.0).max(16.0)
        } else {
            req.required_clear_radius_m.max(15.0)
        }
    } else {
        req.required_clear_radius_m.max(15.0)
    };

    let (fast_lz, masked_lz, rp_asl) = store.with_reader(|view| {
        let fast = scan_fast_lz(
            view,
            req.target_xy,
            req.friendly_origin_xy,
            req_r,
            &req.threat_origins,
        );
        let masked = scan_masked_lz(
            view,
            req.target_xy,
            req.friendly_origin_xy,
            req_r + 1.0,
            &req.threat_origins,
            &fast,
        );
        let rp_xy = find_dismount_rp(view, req.target_xy, req.friendly_origin_xy, (170.0, 340.0));
        let rp_z = view.elev_at(rp_xy[0], rp_xy[1]);
        (
            fast,
            masked,
            [round1(rp_xy[0]), round1(rp_xy[1]), round1(rp_z)],
        )
    });

    if req.mark_in_eden && coordinator.is_eden_live() {
        let markers = vec![
            json!({
                "x": fast_lz.pos_xy_asl[0],
                "y": fast_lz.pos_xy_asl[1],
                "shape": "ICON",
                "marker_type": "hd_pickup",
                "color": "ColorWEST",
                "text": format!("FAST LZ ({:.0}m)", fast_lz.standoff_m),
                "a": 0.85,
                "b": 0.85,
                "angle_deg": 0.0,
                "alpha": 0.9
            }),
            json!({
                "x": masked_lz.pos_xy_asl[0],
                "y": masked_lz.pos_xy_asl[1],
                "shape": "ICON",
                "marker_type": "hd_pickup",
                "color": "ColorGUER",
                "text": format!("MASKED LZ ({:.0}m)", masked_lz.standoff_m),
                "a": 0.85,
                "b": 0.85,
                "angle_deg": 0.0,
                "alpha": 0.9
            }),
            json!({
                "x": rp_asl[0],
                "y": rp_asl[1],
                "shape": "ICON",
                "marker_type": "hd_join",
                "color": "ColorYellow",
                "text": "DISMOUNT RP",
                "a": 0.80,
                "b": 0.80,
                "angle_deg": 0.0,
                "alpha": 0.9
            }),
        ];
        let _ = coordinator.call_sqf(
            "draw_overlay",
            json!({
                "clear_existing": false,
                "markers": markers,
                "polylines": [],
                "comments": [],
                "notification": "AI Bridge: Marked Fast LZ, Masked LZ & Dismount RP"
            }),
            Duration::from_secs(6),
        );
    }

    Ok(FindLzsResponse {
        fast_lz,
        masked_lz,
        dismount_rp_xy_asl: rp_asl,
    })
}

/// Finds an approach-side concealed/defilade ground dismount rally point `(170..340m)` off `target_xy`.
pub fn find_dismount_rp(
    view: &TerrainReadView<'_>,
    target_xy: [f64; 2],
    friendly_origin_xy: Option<[f64; 2]>,
    standoff_r: (f64, f64),
) -> [f64; 2] {
    let tx = target_xy[0];
    let ty = target_xy[1];
    let tz = view.elev_at(tx, ty);
    let wsize = view.world_size_m();

    let (ux, uy) = if let Some([fx, fy]) = friendly_origin_xy {
        let dx = fx - tx;
        let dy = fy - ty;
        let n = dx.hypot(dy).max(1.0);
        (dx / n, dy / n)
    } else {
        (-1.0, 0.0)
    };

    let mut best_xy = [tx + ux * 220.0, ty + uy * 220.0];
    let mut best_score = f64::NEG_INFINITY;

    let step = 30.0;
    let r_max = standoff_r.1;
    let n = ((2.0 * r_max) / step).ceil() as isize;
    for iy in -n..=n {
        for ix in -n..=n {
            let cx = tx + (ix as f64) * step * 0.5;
            let cy = ty + (iy as f64) * step * 0.5;
            if wsize > 0.0 && (cx < 20.0 || cy < 20.0 || cx > wsize - 20.0 || cy > wsize - 20.0) {
                continue;
            }
            let d = (cx - tx).hypot(cy - ty);
            if d < standoff_r.0 || d > standoff_r.1 {
                continue;
            }
            if view.surface_at(cx, cy).is_water {
                continue;
            }
            let (_, sl) = view.normal_and_slope(cx, cy);
            if sl > 20.0 {
                continue;
            }
            let align = ((cx - tx) * ux + (cy - ty) * uy) / d;
            if align < -0.15 {
                continue;
            }
            let (clear_r, tree_cover) = point_clearance_and_cover(view, cx, cy);
            if clear_r < 4.5 {
                continue;
            }
            let cz = view.elev_at(cx, cy);
            let defilade = if cz < tz - 2.0 { 14.0 } else { 0.0 };
            let conceal = (tree_cover.min(10) as f64) * 2.2;
            let sc = align * 26.0 + defilade + conceal - (d - 230.0).abs() * 0.08;
            if sc > best_score {
                best_score = sc;
                best_xy = [round1(cx), round1(cy)];
            }
        }
    }

    best_xy
}

/// Solves a helicopter direct or terrain-masked NOE insertion, LZ selection, foot dash,
/// and Wave 1/2/3 shuttle schedule.
#[allow(clippy::too_many_arguments)]
pub fn solve_helicopter_route(
    store: &WorldTerrainStore,
    spec: &VehiclePhysicsSpec,
    start_xy: [f64; 2],
    goal_xy: [f64; 2],
    cap_radius_m: f64,
    mode: RouteMode,
    threat_origins: &[[f64; 2]],
    infantry_gear_kg: f64,
    cold_spool_s: f64,
) -> SolveRouteResponse {
    let req_r = if spec.rotor_radius_m > 3.0 {
        (spec.rotor_radius_m * 2.2 + 4.0).max(18.0)
    } else {
        22.0
    };

    let (fast_lz, masked_lz, noe_pts) = store.with_reader(|view| {
        let fast = scan_fast_lz(view, goal_xy, Some(start_xy), req_r, threat_origins);
        let masked = scan_masked_lz(
            view,
            goal_xy,
            Some(start_xy),
            req_r + 1.0,
            threat_origins,
            &fast,
        );
        let chosen_lz = if mode == RouteMode::Tactical {
            [masked.pos_xy_asl[0], masked.pos_xy_asl[1]]
        } else {
            [fast.pos_xy_asl[0], fast.pos_xy_asl[1]]
        };
        let pts = if mode == RouteMode::Tactical {
            compute_noe_valley_corridor(view, start_xy, chosen_lz, threat_origins)
        } else {
            vec![
                [round1(start_xy[0]), round1(start_xy[1])],
                [round1(chosen_lz[0]), round1(chosen_lz[1])],
            ]
        };
        (fast, masked, pts)
    });

    let chosen = if mode == RouteMode::Tactical {
        &masked_lz
    } else {
        &fast_lz
    };
    let lz_xy = [chosen.pos_xy_asl[0], chosen.pos_xy_asl[1]];

    let air_dist_m: f64 = noe_pts
        .windows(2)
        .map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]))
        .sum();

    let vmax_ms = (spec.max_speed_kmh.max(180.0)) / 3.6;
    let cruise_ms = if mode == RouteMode::Tactical {
        vmax_ms * 0.85
    } else {
        vmax_ms * 0.96
    };
    let t_accel = 13.0;
    let t_flare = if mode == RouteMode::Tactical {
        27.0
    } else {
        22.0
    };
    let cruise_d = (air_dist_m - 1020.0).max(0.0);
    let t_touch = cold_spool_s + t_accel + cruise_d / cruise_ms + t_flare;
    let t_unload = 6.0;

    let foot_raw_d = ((goal_xy[0] - lz_xy[0]).hypot(goal_xy[1] - lz_xy[1]) - cap_radius_m).max(0.0);
    let foot_s = if foot_raw_d > 8.0 {
        let foot = solve_infantry_route(store, spec, lz_xy, goal_xy, infantry_gear_kg, true);
        let scale = if foot.distance_m > cap_radius_m {
            ((foot.distance_m - cap_radius_m) / foot.distance_m).clamp(0.0, 1.0)
        } else {
            0.0
        };
        foot.lead_boots_s * scale
    } else {
        0.0
    };
    let t_boots_w1 = t_touch + t_unload + foot_s;

    // Hot-turnaround Wave 2 & Wave 3 shuttle times.
    let hot_rtb_s = 16.0 + (air_dist_m - 950.0).max(0.0) / (vmax_ms * 0.94) + 21.0;
    let hot_in_s = 12.0 + cruise_d / cruise_ms + t_flare;
    let board_s = 12.0;
    let w2_touch = (t_touch + t_unload + 4.0) + hot_rtb_s + board_s + hot_in_s;
    let w2_boots = w2_touch + t_unload + foot_s;
    let w3_touch = (w2_touch + t_unload + 4.0) + hot_rtb_s + board_s + hot_in_s;
    let w3_boots = w3_touch + t_unload + foot_s;

    let landmarks = store.describe_route_landmarks(&noe_pts);
    let pax = spec.cargo_seats.max(8);

    SolveRouteResponse {
        reachable: true,
        spec: spec.clone(),
        mode,
        distance_m: round1(air_dist_m),
        distance_km: ((air_dist_m / 1000.0) * 100.0).round() / 100.0,
        paved_pct: 0.0,
        track_pct: 0.0,
        offroad_pct: 100.0,
        min_obs_clearance_m: chosen.clear_radius_m,
        vehicle_halt_s: round1(t_touch),
        lead_boots_s: round1(t_boots_w1),
        lead_boots_mmss: format_mmss(t_boots_w1),
        time_saved_vs_road_s: None,
        avg_speed_kmh: round1((air_dist_m / (t_touch - cold_spool_s).max(1.0)) * 3.6),
        peak_speed_kmh: round1(cruise_ms * 3.6),
        dismount_rp_xy: Some(lz_xy),
        via_landmarks: landmarks,
        phase_ticks: Vec::new(),
        points: noe_pts,
        helicopter: Some(HelicopterMissionDetails {
            pax_per_wave: pax,
            fast_lz_xy: [fast_lz.pos_xy_asl[0], fast_lz.pos_xy_asl[1]],
            masked_lz_xy: [masked_lz.pos_xy_asl[0], masked_lz.pos_xy_asl[1]],
            touchdown_s: round1(t_touch),
            touchdown_mmss: format_mmss(t_touch),
            foot_dash_m: round1(foot_raw_d),
            wave2_boots_mmss: format_mmss(w2_boots),
            wave3_boots_mmss: format_mmss(w3_boots),
        }),
    }
}

fn scan_fast_lz(
    view: &TerrainReadView<'_>,
    target_xy: [f64; 2],
    friendly_origin_xy: Option<[f64; 2]>,
    req_r: f64,
    threats: &[[f64; 2]],
) -> LandingZoneCandidate {
    let tx = target_xy[0];
    let ty = target_xy[1];
    if let Some((sl, clr)) = check_rotor_clear(view, tx, ty, req_r) {
        let exp = count_threat_los(view, [tx, ty], threats);
        return LandingZoneCandidate {
            pos_xy_asl: [round1(tx), round1(ty), round1(view.elev_at(tx, ty))],
            standoff_m: 0.0,
            slope_deg: round1(sl),
            clear_radius_m: round1(clr),
            exposed_to_threats: exp,
        };
    }

    let (ux, uy) = friendly_unit_vec(target_xy, friendly_origin_xy);
    for r_step in 1..=24_usize {
        let r = (r_step as f64) * 20.0;
        let n_ang = ((2.0 * std::f64::consts::PI * r) / 24.0).ceil() as usize;
        let mut best: Option<(f64, LandingZoneCandidate)> = None;
        for k in 0..n_ang.max(12) {
            let ang = 2.0 * std::f64::consts::PI * (k as f64) / (n_ang.max(12) as f64);
            let cx = tx + r * ang.cos();
            let cy = ty + r * ang.sin();
            if let Some((sl, clr)) = check_rotor_clear(view, cx, cy, req_r) {
                let align = ((cx - tx) * ux + (cy - ty) * uy) / r;
                if best.as_ref().is_none_or(|(b, _)| align > *b) {
                    let exp = count_threat_los(view, [cx, cy], threats);
                    best = Some((
                        align,
                        LandingZoneCandidate {
                            pos_xy_asl: [round1(cx), round1(cy), round1(view.elev_at(cx, cy))],
                            standoff_m: round1(r),
                            slope_deg: round1(sl),
                            clear_radius_m: round1(clr),
                            exposed_to_threats: exp,
                        },
                    ));
                }
            }
        }
        if let Some((_, cand)) = best {
            return cand;
        }
    }

    let fx = tx + ux * 180.0;
    let fy = ty + uy * 180.0;
    LandingZoneCandidate {
        pos_xy_asl: [round1(fx), round1(fy), round1(view.elev_at(fx, fy))],
        standoff_m: 180.0,
        slope_deg: round1(view.normal_and_slope(fx, fy).1),
        clear_radius_m: req_r,
        exposed_to_threats: count_threat_los(view, [fx, fy], threats),
    }
}

fn scan_masked_lz(
    view: &TerrainReadView<'_>,
    target_xy: [f64; 2],
    friendly_origin_xy: Option<[f64; 2]>,
    req_r: f64,
    threats: &[[f64; 2]],
    fallback: &LandingZoneCandidate,
) -> LandingZoneCandidate {
    let tx = target_xy[0];
    let ty = target_xy[1];
    let (ux, uy) = friendly_unit_vec(target_xy, friendly_origin_xy);
    let mut best_score = f64::NEG_INFINITY;
    let mut best = fallback.clone();

    let mut r = 260.0;
    while r <= 740.0 {
        let n_ang = (((2.0 * std::f64::consts::PI * r) / 36.0).ceil() as usize).max(16);
        for k in 0..n_ang {
            let ang = 2.0 * std::f64::consts::PI * (k as f64) / (n_ang as f64);
            let cx = tx + r * ang.cos();
            let cy = ty + r * ang.sin();
            if let Some((sl, clr)) = check_rotor_clear(view, cx, cy, req_r) {
                let exp = count_threat_los(view, [cx, cy], threats);
                let align = ((cx - tx) * ux + (cy - ty) * uy) / r;
                let sc = -(exp as f64) * 55.0 + align * 18.0 - r * 0.035;
                if sc > best_score {
                    best_score = sc;
                    best = LandingZoneCandidate {
                        pos_xy_asl: [round1(cx), round1(cy), round1(view.elev_at(cx, cy))],
                        standoff_m: round1(r),
                        slope_deg: round1(sl),
                        clear_radius_m: round1(clr),
                        exposed_to_threats: exp,
                    };
                }
            }
        }
        r += 35.0;
    }

    best
}

fn check_rotor_clear(view: &TerrainReadView<'_>, x: f64, y: f64, req_r: f64) -> Option<(f64, f64)> {
    let wsize = view.world_size_m();
    if wsize > 0.0 && (x < 35.0 || y < 35.0 || x > wsize - 35.0 || y > wsize - 35.0) {
        return None;
    }
    if view.surface_at(x, y).is_water {
        return None;
    }
    let (_, sl) = view.normal_and_slope(x, y);
    if sl > 12.0 {
        return None;
    }
    let (clr, _) = point_clearance_and_cover(view, x, y);
    if clr < req_r {
        return None;
    }
    Some((sl, clr.min(60.0)))
}

fn point_clearance_and_cover(view: &TerrainReadView<'_>, x: f64, y: f64) -> (f64, usize) {
    let gx = (x / 64.0).floor() as i32;
    let gy = (y / 64.0).floor() as i32;
    let mut min_clr = 60.0_f64;
    let mut cover_cnt = 0_usize;
    for dy in -1..=1 {
        for dx in -1..=1 {
            for o in view.cell_obstacles(gx + dx, gy + dy) {
                if matches!(
                    o.category,
                    ObstacleCategory::Building
                        | ObstacleCategory::Wall
                        | ObstacleCategory::Rock
                        | ObstacleCategory::Tree
                        | ObstacleCategory::Pole
                        | ObstacleCategory::MissionObject
                ) {
                    let d = (o.pos_xy_asl[0] - x).hypot(o.pos_xy_asl[1] - y);
                    min_clr = min_clr.min((d - o.radius_m).max(0.0));
                    if d <= 30.0 {
                        cover_cnt += 1;
                    }
                }
            }
        }
    }
    (min_clr, cover_cnt)
}

fn count_threat_los(view: &TerrainReadView<'_>, lz_xy: [f64; 2], threats: &[[f64; 2]]) -> usize {
    let mut count = 0_usize;
    for &[thx, thy] in threats {
        let d = (lz_xy[0] - thx).hypot(lz_xy[1] - thy);
        if (150.0..=4500.0).contains(&d) {
            let los = raycast_3d_view(view, [thx, thy], 4.5, lz_xy, 8.0, true);
            if los.clear {
                count += 1;
            }
        }
    }
    count
}

fn compute_noe_valley_corridor(
    view: &TerrainReadView<'_>,
    start_xy: [f64; 2],
    end_xy: [f64; 2],
    threats: &[[f64; 2]],
) -> Vec<[f64; 2]> {
    let min_x = start_xy[0].min(end_xy[0]) - 900.0;
    let min_y = start_xy[1].min(end_xy[1]) - 900.0;
    let max_x = start_xy[0].max(end_xy[0]) + 900.0;
    let max_y = start_xy[1].max(end_xy[1]) + 900.0;
    let step = 180.0;
    let nx = (((max_x - min_x) / step).ceil() as usize + 1).clamp(4, 180);
    let ny = (((max_y - min_y) / step).ceil() as usize + 1).clamp(4, 180);

    let mut elev = vec![0.0_f64; nx * ny];
    let mut base_z = f64::INFINITY;
    for iy in 0..ny {
        for ix in 0..nx {
            let z = view.elev_at(min_x + ix as f64 * step, min_y + iy as f64 * step);
            elev[iy * nx + ix] = z;
            base_z = base_z.min(z);
        }
    }

    let snap = |p: [f64; 2]| -> usize {
        let ix = (((p[0] - min_x) / step).round() as isize).clamp(0, (nx - 1) as isize) as usize;
        let iy = (((p[1] - min_y) / step).round() as isize).clamp(0, (ny - 1) as isize) as usize;
        iy * nx + ix
    };
    let src = snap(start_xy);
    let dst = snap(end_xy);

    #[derive(Copy, Clone, PartialEq)]
    struct AirNode {
        f: f64,
        id: usize,
    }
    impl Eq for AirNode {}
    impl Ord for AirNode {
        fn cmp(&self, o: &Self) -> Ordering {
            o.f.partial_cmp(&self.f).unwrap_or(Ordering::Equal)
        }
    }
    impl PartialOrd for AirNode {
        fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
            Some(self.cmp(o))
        }
    }

    let mut g = vec![f64::INFINITY; nx * ny];
    let mut par = vec![usize::MAX; nx * ny];
    let mut pq = BinaryHeap::new();
    g[src] = 0.0;
    pq.push(AirNode { f: 0.0, id: src });

    let nbrs: [(isize, isize); 8] = [
        (1, 0),
        (-1, 0),
        (0, 1),
        (0, -1),
        (1, 1),
        (1, -1),
        (-1, 1),
        (-1, -1),
    ];

    while let Some(AirNode { id: u, .. }) = pq.pop() {
        if u == dst {
            break;
        }
        let ux_i = u % nx;
        let uy_i = u / nx;
        let ux_w = min_x + ux_i as f64 * step;
        let uy_w = min_y + uy_i as f64 * step;

        for &(dx, dy) in &nbrs {
            let vxi = ux_i as isize + dx;
            let vyi = uy_i as isize + dy;
            if vxi < 0 || vyi < 0 || (vxi as usize) >= nx || (vyi as usize) >= ny {
                continue;
            }
            let v = (vyi as usize) * nx + (vxi as usize);
            let vx_w = min_x + vxi as f64 * step;
            let vy_w = min_y + vyi as f64 * step;
            let d = (vx_w - ux_w).hypot(vy_w - uy_w);
            let rel_alt = (elev[v] - base_z).max(0.0);
            let alt_pen = (rel_alt / 180.0) * 0.32;
            let mut thr_pen = 0.0_f64;
            for &[thx, thy] in threats {
                let dt = (vx_w - thx).hypot(vy_w - thy);
                if dt < 2800.0 {
                    thr_pen += ((2800.0 - dt) / 2800.0).powi(2) * 0.95;
                }
            }
            let ng = g[u] + d * (1.0 + alt_pen + thr_pen);
            if ng < g[v] {
                g[v] = ng;
                par[v] = u;
                let h = (end_xy[0] - vx_w).hypot(end_xy[1] - vy_w);
                pq.push(AirNode { f: ng + h, id: v });
            }
        }
    }

    let mut chain = Vec::new();
    let mut cur = dst;
    while cur != usize::MAX && chain.len() < 2048 {
        chain.push(cur);
        if cur == src {
            break;
        }
        cur = par[cur];
    }
    chain.reverse();

    let mut out = vec![[round1(start_xy[0]), round1(start_xy[1])]];
    for &nid in chain
        .iter()
        .skip(1)
        .take(chain.len().saturating_sub(2))
        .step_by(2)
    {
        let ix = nid % nx;
        let iy = nid / nx;
        out.push([
            round1(min_x + ix as f64 * step),
            round1(min_y + iy as f64 * step),
        ]);
    }
    out.push([round1(end_xy[0]), round1(end_xy[1])]);
    out
}

fn friendly_unit_vec(target_xy: [f64; 2], friendly_origin_xy: Option<[f64; 2]>) -> (f64, f64) {
    if let Some([fx, fy]) = friendly_origin_xy {
        let dx = fx - target_xy[0];
        let dy = fy - target_xy[1];
        let n = dx.hypot(dy).max(1.0);
        (dx / n, dy / n)
    } else {
        (-1.0, 0.0)
    }
}

#[inline]
fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}
