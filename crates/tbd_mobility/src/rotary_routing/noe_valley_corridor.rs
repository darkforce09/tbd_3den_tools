//! Terrain-masked NOE valley corridor solver and multi-wave rotary shuttle schedule.

use crate::ground_routing::solve_infantry_route;
use crate::kinematics::format_mmss;
use crate::rotary_routing::landing_zone_scanner::{round1, scan_fast_lz, scan_masked_lz};
use std::cmp::Ordering;
use std::collections::BinaryHeap;
use tbd_protocol::messages::mobility::{
    HelicopterMissionDetails, RouteMode, SolveRouteResponse, VehiclePhysicsSpec,
};
use tbd_terrain::TerrainWorld;

/// Solves a helicopter direct or terrain-masked NOE insertion, LZ selection, foot dash,
/// and Wave 1/2/3 shuttle schedule purely on `world`.
#[allow(clippy::too_many_arguments)]
pub fn solve_helicopter_route(
    world: &TerrainWorld,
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

    let fast_lz = scan_fast_lz(world, goal_xy, Some(start_xy), req_r, threat_origins);
    let masked_lz = scan_masked_lz(
        world,
        goal_xy,
        Some(start_xy),
        req_r + 1.0,
        threat_origins,
        &fast_lz,
    );
    let chosen = if mode == RouteMode::Tactical {
        &masked_lz
    } else {
        &fast_lz
    };
    let lz_xy = [chosen.pos_xy_asl[0], chosen.pos_xy_asl[1]];
    let noe_pts = if mode == RouteMode::Tactical {
        compute_noe_valley_corridor(world, start_xy, lz_xy, threat_origins)
    } else {
        vec![
            [round1(start_xy[0]), round1(start_xy[1])],
            [round1(lz_xy[0]), round1(lz_xy[1])],
        ]
    };

    let air_dist_m: f64 = noe_pts
        .windows(2)
        .map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]))
        .sum();

    let vmax_ms = spec.max_speed_kmh.max(180.0) / 3.6;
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
        let foot = solve_infantry_route(world, spec, lz_xy, goal_xy, infantry_gear_kg, true);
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

    let hot_rtb_s = 16.0 + (air_dist_m - 950.0).max(0.0) / (vmax_ms * 0.94) + 21.0;
    let hot_in_s = 12.0 + cruise_d / cruise_ms + t_flare;
    let board_s = 12.0;
    let w2_touch = (t_touch + t_unload + 4.0) + hot_rtb_s + board_s + hot_in_s;
    let w2_boots = w2_touch + t_unload + foot_s;
    let w3_touch = (w2_touch + t_unload + 4.0) + hot_rtb_s + board_s + hot_in_s;
    let w3_boots = w3_touch + t_unload + foot_s;

    let landmarks = world.describe_route_landmarks(&noe_pts);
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

fn compute_noe_valley_corridor(
    world: &TerrainWorld,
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
            let z = world.elev_at(min_x + ix as f64 * step, min_y + iy as f64 * step);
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
