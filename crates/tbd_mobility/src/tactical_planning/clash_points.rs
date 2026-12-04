//! Equal-time meeting-engagement clash point solver (`|T_A(x,y) - T_B(x,y)| <= tolerance_s`).

use crate::ground_routing::solve_ground_or_infantry;
use crate::kinematics::format_mmss;
use crate::tactical_planning::race_matrix::ResolvedForceElement;
use crate::tactical_planning::route_dispatcher::{round1, solve_route_pure};
use tbd_protocol::messages::mobility::{
    ClashPoint, ClashPointsResponse, RouteMode, SolveRouteRequest,
};
use tbd_terrain::TerrainWorld;

/// Predicts spatially deduplicated equal-time meeting-engagement clash points along
/// the primary corridor and road junctions between `force_a` and `force_b`.
pub fn compute_clash_points(
    world: &TerrainWorld,
    force_a: &ResolvedForceElement,
    force_b: &ResolvedForceElement,
    tolerance_s: f64,
    min_separation_m: f64,
) -> ClashPointsResponse {
    let ax = force_a.start_xy[0];
    let ay = force_a.start_xy[1];
    let bx = force_b.start_xy[0];
    let by = force_b.start_xy[1];
    let tol = tolerance_s.clamp(1.0, 45.0);
    let min_sep = min_separation_m.max(100.0);

    let route_ab = solve_route_pure(
        world,
        &force_a.spec,
        force_a.start_xy,
        &SolveRouteRequest {
            class_name: force_a.spec.class_name.clone(),
            entity_id: None,
            physics_override: Some(force_a.spec.clone()),
            start_xy: Some(force_a.start_xy),
            goal_xy: force_b.start_xy,
            cap_radius_m: 10.0,
            mode: RouteMode::Terrain,
            threat_origins: Vec::new(),
            infantry_gear_kg: 16.0,
            cold_start_s: None,
            compare_road_baseline: false,
            draw_in_eden: false,
            draw_color: String::new(),
        },
    );

    let mut sample_pts: Vec<[f64; 2]> = Vec::new();
    if route_ab.points.len() >= 2 {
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

    let mx = 0.5 * (ax + bx);
    let my = 0.5 * (ay + by);
    let span_r = 0.35 * (bx - ax).hypot(by - ay);
    for rd in world.query_roads_bbox(mx - span_r, my - span_r, mx + span_r, my + span_r) {
        sample_pts.push([
            0.5 * (rd.beg_xy_asl[0] + rd.end_xy_asl[0]),
            0.5 * (rd.beg_xy_asl[1] + rd.end_xy_asl[1]),
        ]);
    }

    let va_nom = (force_a.spec.max_speed_kmh / 3.6).max(3.0);
    let vb_nom = (force_b.spec.max_speed_kmh / 3.6).max(3.0);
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
            world,
            &force_a.spec,
            force_a.start_xy,
            cand,
            RouteMode::Terrain,
            &[],
            16.0,
            1.6,
        );
        let rb = solve_ground_or_infantry(
            world,
            &force_b.spec,
            force_b.start_xy,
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

    raw_clashes.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap_or(std::cmp::Ordering::Equal));

    let mut accepted: Vec<ClashPoint> = Vec::new();
    let desc = format!("{} vs {}", force_a.label, force_b.label);
    for (diff, avg_t, xy) in &raw_clashes {
        if *diff > tol && !accepted.is_empty() {
            continue;
        }
        if *diff <= tol * 2.0
            && accepted
                .iter()
                .all(|c| (c.pos_xy_asl[0] - xy[0]).hypot(c.pos_xy_asl[1] - xy[1]) >= min_sep)
        {
            let z = world.elev_at(xy[0], xy[1]);
            accepted.push(ClashPoint {
                pos_xy_asl: [round1(xy[0]), round1(xy[1]), round1(z)],
                clash_time_s: round1(*avg_t),
                clash_time_mmss: format_mmss(*avg_t),
                near_landmark: world.nearest_landmark_label(xy[0], xy[1]),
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

    ClashPointsResponse {
        clash_points: accepted,
    }
}
