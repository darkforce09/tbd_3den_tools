//! 22-iteration obstacle-repulsive elastic smoothing, infantry march solver,
//! and ground route response assembly.

use crate::ground_routing::corridor_field::{CorridorField, RCODE_NONE};
use crate::ground_routing::edge_cost_evaluator::eval_point_speed;
use crate::ground_routing::lazy_theta_star::search_lazy_theta_star;
use crate::kinematics::{
    DerivedDynamics, RouteStation, eval_infantry_speed_ms, format_mmss,
    integrate_longitudinal_profile,
};
use tbd_protocol::messages::mobility::{
    PhaseTick, RouteMode, SolveRouteResponse, VehiclePhysicsSpec,
};
use tbd_protocol::messages::terrain::SurfaceClassPhysics;
use tbd_terrain::TerrainWorld;

/// Solves a ground vehicle or dismounted infantry trajectory purely on `world`.
#[allow(clippy::too_many_arguments)]
pub fn solve_ground_or_infantry(
    world: &TerrainWorld,
    spec: &VehiclePhysicsSpec,
    start_xy: [f64; 2],
    goal_xy: [f64; 2],
    mode: RouteMode,
    threat_origins: &[[f64; 2]],
    infantry_gear_kg: f64,
    cold_start_s: f64,
) -> SolveRouteResponse {
    if spec.simulation.eq_ignore_ascii_case("soldier") {
        return solve_infantry_route(world, spec, start_xy, goal_xy, infantry_gear_kg, false);
    }

    let dyn_p = DerivedDynamics::from_spec(spec);
    let field = CorridorField::build(world, start_xy, goal_xy);
    let Some(chain) = search_lazy_theta_star(
        world,
        &field,
        &dyn_p,
        mode,
        threat_origins,
        start_xy,
        goal_xy,
    ) else {
        return unreachable_response(spec, mode);
    };

    let mut dense: Vec<[f64; 2]> = vec![start_xy];
    for (idx, &nid) in chain.iter().enumerate() {
        let (wx, wy) = if idx + 1 == chain.len() {
            (goal_xy[0], goal_xy[1])
        } else {
            field.mob_xy(nid)
        };
        let prev = dense.last().copied().unwrap_or(start_xy);
        let seg = (wx - prev[0]).hypot(wy - prev[1]);
        if seg < 1.5 {
            continue;
        }
        let nsub = ((seg / 12.0).ceil() as usize).max(1);
        for s in 1..=nsub {
            let f = (s as f64) / (nsub as f64);
            dense.push([prev[0] + f * (wx - prev[0]), prev[1] + f * (wy - prev[1])]);
            if dense.len() >= 4096 {
                break;
            }
        }
    }

    // 22 iterations of obstacle-safe elastic curvature smoothing + EDT repulsive push.
    for _ in 0..22 {
        if dense.len() < 3 {
            break;
        }
        for i in 1..dense.len() - 1 {
            let tx = 0.5 * (dense[i - 1][0] + dense[i + 1][0]);
            let ty = 0.5 * (dense[i - 1][1] + dense[i + 1][1]);
            let mut nx = dense[i][0] + 0.28 * (tx - dense[i][0]);
            let mut ny = dense[i][1] + 0.28 * (ty - dense[i][1]);

            let (dh, dt, rc, _, _) = field.sample(nx, ny);
            let clr = (dh - dyn_p.veh_radius_m).min(dt - dyn_p.veh_radius_m);
            if (rc == RCODE_NONE || mode == RouteMode::Offroad) && clr < 3.0 {
                let st = field.ob_step;
                let (dhr, dtr, _, _, _) = field.sample(nx + st, ny);
                let (dhl, dtl, _, _, _) = field.sample(nx - st, ny);
                let (dhu, dtu, _, _, _) = field.sample(nx, ny + st);
                let (dhd, dtd, _, _, _) = field.sample(nx, ny - st);
                let gx = dhr.min(dtr) - dhl.min(dtl);
                let gy = dhu.min(dtu) - dhd.min(dtd);
                let gl = gx.hypot(gy);
                if gl > 1e-3 {
                    nx += 0.60 * (gx / gl);
                    ny += 0.60 * (gy / gl);
                }
            }

            let dir_x = dense[i + 1][0] - dense[i - 1][0];
            let dir_y = dense[i + 1][1] - dense[i - 1][1];
            let dl = dir_x.hypot(dir_y);
            if dl > 0.5
                && let Some((v_ok, _, marg, _, _)) = eval_point_speed(
                    world,
                    &field,
                    &dyn_p,
                    mode,
                    threat_origins,
                    nx,
                    ny,
                    dir_x / dl,
                    dir_y / dl,
                    true,
                )
                && v_ok > 0.2
                && marg >= 0.28
            {
                dense[i] = [nx, ny];
            }
        }
    }

    let mut stations = Vec::with_capacity(dense.len());
    for i in 0..dense.len() {
        let (ux, uy) = if i + 1 < dense.len() {
            let dx = dense[i + 1][0] - dense[i][0];
            let dy = dense[i + 1][1] - dense[i][1];
            let dl = dx.hypot(dy).max(1e-3);
            (dx / dl, dy / dl)
        } else if i > 0 {
            let dx = dense[i][0] - dense[i - 1][0];
            let dy = dense[i][1] - dense[i - 1][1];
            let dl = dx.hypot(dy).max(1e-3);
            (dx / dl, dy / dl)
        } else {
            (1.0, 0.0)
        };

        let z = world.elev_at(dense[i][0], dense[i][1]);
        let (v_cap, _, marg, surf, rcat) = eval_point_speed(
            world,
            &field,
            &dyn_p,
            mode,
            threat_origins,
            dense[i][0],
            dense[i][1],
            ux,
            uy,
            true,
        )
        .unwrap_or((
            1.8,
            1.0,
            2.0,
            SurfaceClassPhysics {
                name: "default".into(),
                rough: 0.08,
                max_speed_coef: 0.9,
                mu_lat: 0.74,
                is_water: false,
            },
            0,
        ));

        stations.push(RouteStation {
            x: dense[i][0],
            y: dense[i][1],
            z,
            v_cap_ms: v_cap.max(1.5),
            rough: surf.rough,
            mu_lat: surf.mu_lat,
            road_cat: rcat,
            clearance_m: marg,
        });
    }

    let prof = integrate_longitudinal_profile(&dyn_p, &stations, cold_start_s, 0.0);
    let dismount_s = if spec.cargo_seats == 0 {
        0.0
    } else if spec.cargo_seats <= 6 {
        3.5
    } else {
        5.5
    };
    let boots_s = prof.vehicle_halt_s + dismount_s;
    let landmarks = world.describe_route_landmarks(&prof.decimated_points);

    SolveRouteResponse {
        reachable: true,
        spec: spec.clone(),
        mode,
        distance_m: prof.distance_m,
        distance_km: ((prof.distance_m / 1000.0) * 100.0).round() / 100.0,
        paved_pct: prof.paved_pct,
        track_pct: prof.track_pct,
        offroad_pct: prof.offroad_pct,
        min_obs_clearance_m: prof.min_clearance_m,
        vehicle_halt_s: prof.vehicle_halt_s,
        lead_boots_s: ((boots_s * 10.0).round()) / 10.0,
        lead_boots_mmss: format_mmss(boots_s),
        time_saved_vs_road_s: None,
        avg_speed_kmh: prof.avg_speed_kmh,
        peak_speed_kmh: prof.peak_speed_kmh,
        dismount_rp_xy: None,
        via_landmarks: landmarks,
        phase_ticks: prof.phase_ticks,
        points: prof.decimated_points,
        helicopter: None,
    }
}

/// Solves a dismounted infantry route over terrain, slopes, and forest cover purely on `world`.
pub fn solve_infantry_route(
    world: &TerrainWorld,
    spec: &VehiclePhysicsSpec,
    start_xy: [f64; 2],
    goal_xy: [f64; 2],
    gear_kg: f64,
    assault_dash: bool,
) -> SolveRouteResponse {
    let d2d = (goal_xy[0] - start_xy[0]).hypot(goal_xy[1] - start_xy[1]);
    let steps = ((d2d / 16.0).ceil() as usize).max(2);

    let mut tot_3d = 0.0_f64;
    let mut tot_t = 0.0_f64;
    let mut peak_v = 0.0_f64;
    let mut next_min = 60.0_f64;
    let mut ticks = Vec::new();
    let mut pts = vec![[round1(start_xy[0]), round1(start_xy[1])]];

    let mut px = start_xy[0];
    let mut py = start_xy[1];
    let mut pz = world.elev_at(px, py);

    for k in 1..=steps {
        let f = (k as f64) / (steps as f64);
        let qx = start_xy[0] + f * (goal_xy[0] - start_xy[0]);
        let qy = start_xy[1] + f * (goal_xy[1] - start_xy[1]);
        let qz = world.elev_at(qx, qy);
        let ds2 = (qx - px).hypot(qy - py);
        let dz = qz - pz;
        let ds3 = ds2.hypot(dz).max(0.2);
        let sin_t = (dz / ds3).clamp(-0.95, 0.95);
        let surf = world.surface_at(qx, qy);
        let is_forest = surf.rough >= 0.11;
        let vm = if surf.is_water {
            1.35
        } else {
            eval_infantry_speed_ms(gear_kg, sin_t, is_forest, assault_dash)
        };
        peak_v = peak_v.max(vm);
        let dt = ds3 / vm;
        while tot_t + dt >= next_min {
            let frac = ((next_min - tot_t) / dt.max(1e-6)).clamp(0.0, 1.0);
            ticks.push(PhaseTick {
                time_s: next_min as u32,
                label: format_mmss(next_min),
                xy: [round1(px + frac * (qx - px)), round1(py + frac * (qy - py))],
                speed_kmh: round1(vm * 3.6),
            });
            next_min += 60.0;
        }
        tot_t += dt;
        tot_3d += ds3;
        px = qx;
        py = qy;
        pz = qz;
        if k == steps || k % 4 == 0 {
            pts.push([round1(qx), round1(qy)]);
        }
    }

    let landmarks = world.describe_route_landmarks(&pts);
    SolveRouteResponse {
        reachable: true,
        spec: spec.clone(),
        mode: RouteMode::Terrain,
        distance_m: round1(tot_3d),
        distance_km: ((tot_3d / 1000.0) * 100.0).round() / 100.0,
        paved_pct: 0.0,
        track_pct: 0.0,
        offroad_pct: 100.0,
        min_obs_clearance_m: 2.0,
        vehicle_halt_s: round1(tot_t),
        lead_boots_s: round1(tot_t),
        lead_boots_mmss: format_mmss(tot_t),
        time_saved_vs_road_s: None,
        avg_speed_kmh: round1((tot_3d / tot_t.max(0.5)) * 3.6),
        peak_speed_kmh: round1(peak_v * 3.6),
        dismount_rp_xy: None,
        via_landmarks: landmarks,
        phase_ticks: ticks,
        points: pts,
        helicopter: None,
    }
}

pub(crate) fn unreachable_response(
    spec: &VehiclePhysicsSpec,
    mode: RouteMode,
) -> SolveRouteResponse {
    SolveRouteResponse {
        reachable: false,
        spec: spec.clone(),
        mode,
        distance_m: 0.0,
        distance_km: 0.0,
        paved_pct: 0.0,
        track_pct: 0.0,
        offroad_pct: 0.0,
        min_obs_clearance_m: 0.0,
        vehicle_halt_s: 0.0,
        lead_boots_s: 0.0,
        lead_boots_mmss: "T+00:00".to_string(),
        time_saved_vs_road_s: None,
        avg_speed_kmh: 0.0,
        peak_speed_kmh: 0.0,
        dismount_rp_xy: None,
        via_landmarks: Vec::new(),
        phase_ticks: Vec::new(),
        points: Vec::new(),
        helicopter: None,
    }
}

#[inline]
fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}
