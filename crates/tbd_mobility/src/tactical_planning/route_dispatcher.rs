//! Pure single-route dispatcher across wheeled, tracked, rotary-wing, fixed-wing, and infantry specs.

use crate::ground_routing::{solve_ground_or_infantry, solve_infantry_route};
use crate::kinematics::format_mmss;
use crate::rotary_routing::{find_dismount_rp, solve_helicopter_route};
use tbd_protocol::messages::mobility::{
    RouteMode, SolveRouteRequest, SolveRouteResponse, VehiclePhysicsSpec,
};
use tbd_terrain::TerrainWorld;

/// Solves a route purely over `world` using a pre-resolved `spec` and `start_xy`.
///
/// Live 3DEN entity lookup, physics config queries, tile warming, and Eden overlay drawing
/// are orchestrated by `tbd_runtime::systems::mobility`.
pub fn solve_route_pure(
    world: &TerrainWorld,
    spec: &VehiclePhysicsSpec,
    start_xy: [f64; 2],
    req: &SolveRouteRequest,
) -> SolveRouteResponse {
    let sim_low = spec.simulation.to_ascii_lowercase();
    let eff_goal = effective_goal_xy(start_xy, req.goal_xy, req.cap_radius_m);

    let mut out = if sim_low.contains("heli") {
        let spool = req.cold_start_s.unwrap_or(18.0);
        solve_helicopter_route(
            world,
            spec,
            start_xy,
            req.goal_xy,
            req.cap_radius_m,
            req.mode,
            &req.threat_origins,
            req.infantry_gear_kg,
            spool,
        )
    } else if sim_low.contains("airplane") {
        solve_fixed_wing_route(spec, start_xy, eff_goal, req.mode, req.cold_start_s)
    } else if req.mode == RouteMode::Tactical && !sim_low.contains("soldier") {
        let rp_xy = find_dismount_rp(world, req.goal_xy, Some(start_xy), (170.0, 340.0));
        let cold = req.cold_start_s.unwrap_or(1.6);
        let mut mounted = solve_ground_or_infantry(
            world,
            spec,
            start_xy,
            rp_xy,
            RouteMode::Tactical,
            &req.threat_origins,
            req.infantry_gear_kg,
            cold,
        );
        if mounted.reachable {
            let foot =
                solve_infantry_route(world, spec, rp_xy, eff_goal, req.infantry_gear_kg, true);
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
            world,
            spec,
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
            world,
            spec,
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

    out
}

/// Adjusts the approach target to the near contest edge for large capture zones (`cap_radius_m >= 60m`).
pub(crate) fn effective_goal_xy(
    start_xy: [f64; 2],
    goal_xy: [f64; 2],
    cap_radius_m: f64,
) -> [f64; 2] {
    if cap_radius_m >= 60.0 {
        let dx = start_xy[0] - goal_xy[0];
        let dy = start_xy[1] - goal_xy[1];
        let dn = dx.hypot(dy).max(1.0);
        if dn > cap_radius_m {
            return [
                goal_xy[0] + (dx / dn) * (cap_radius_m - 10.0),
                goal_xy[1] + (dy / dn) * (cap_radius_m - 10.0),
            ];
        }
    }
    goal_xy
}

fn solve_fixed_wing_route(
    spec: &VehiclePhysicsSpec,
    start_xy: [f64; 2],
    eff_goal: [f64; 2],
    mode: RouteMode,
    cold_start_s: Option<f64>,
) -> SolveRouteResponse {
    let dist = (eff_goal[0] - start_xy[0]).hypot(eff_goal[1] - start_xy[1]);
    let cruise_ms = (spec.max_speed_kmh.max(200.0) / 3.6) * 0.92;
    let cold = cold_start_s.unwrap_or(16.0);
    let t_over = cold + 12.0 + (dist - 380.0).max(0.0) / cruise_ms;
    SolveRouteResponse {
        reachable: true,
        spec: spec.clone(),
        mode,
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
}

#[inline]
pub(crate) fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}
