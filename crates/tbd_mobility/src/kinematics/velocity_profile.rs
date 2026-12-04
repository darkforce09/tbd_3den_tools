//! Coupled Menger-curvature cornering, backward braking, and forward power-limited
//! longitudinal velocity profile integration.

use crate::kinematics::newtonian_dynamics::{AIR_RHO, DerivedDynamics, GRAVITY, format_mmss};
use tbd_protocol::messages::mobility::PhaseTick;

/// Station sample fed into [`integrate_longitudinal_profile`].
#[derive(Debug, Clone, Copy)]
pub struct RouteStation {
    /// World X in meters.
    pub x: f64,
    /// World Y in meters.
    pub y: f64,
    /// Terrain elevation in meters ASL.
    pub z: f64,
    /// Local upper speed cap in m/s (before Menger cornering & braking/accel coupling).
    pub v_cap_ms: f64,
    /// Surface roughness (`0.004..0.20`).
    pub rough: f64,
    /// Lateral grip coefficient (`0.55..1.00`).
    pub mu_lat: f64,
    /// Road category (`0` = offroad, `1` = track, `2` = paved/main road).
    pub road_cat: u8,
    /// Obstacle clearance margin in meters at this station.
    pub clearance_m: f64,
}

/// Integrated longitudinal trajectory result.
#[derive(Debug, Clone)]
pub struct IntegratedProfile {
    /// Total 3D distance in meters.
    pub distance_m: f64,
    /// Paved distance percentage.
    pub paved_pct: f64,
    /// Unpaved track distance percentage.
    pub track_pct: f64,
    /// Cross-country off-road distance percentage.
    pub offroad_pct: f64,
    /// Minimum off-road obstacle clearance margin in meters.
    pub min_clearance_m: f64,
    /// Total time until vehicle halts at destination in seconds.
    pub vehicle_halt_s: f64,
    /// Average moving speed in km/h.
    pub avg_speed_kmh: f64,
    /// Peak longitudinal speed in km/h.
    pub peak_speed_kmh: f64,
    /// Minute-mark phase ticks.
    pub phase_ticks: Vec<PhaseTick>,
    /// Decimated route polyline (~55m spacing).
    pub decimated_points: Vec<[f64; 2]>,
}

/// Integrates coupled Menger-curvature cornering, backward braking, and forward power-limited
/// tractive acceleration along uniformly spaced [`RouteStation`] samples.
pub fn integrate_longitudinal_profile(
    dyn_p: &DerivedDynamics,
    stations: &[RouteStation],
    cold_start_s: f64,
    terminal_speed_ms: f64,
) -> IntegratedProfile {
    let m = stations.len();
    if m < 2 {
        let pt = stations
            .first()
            .map(|s| [round1(s.x), round1(s.y)])
            .unwrap_or([0.0, 0.0]);
        return IntegratedProfile {
            distance_m: 0.0,
            paved_pct: 100.0,
            track_pct: 0.0,
            offroad_pct: 0.0,
            min_clearance_m: 10.0,
            vehicle_halt_s: cold_start_s,
            avg_speed_kmh: 0.0,
            peak_speed_kmh: 0.0,
            phase_ticks: Vec::new(),
            decimated_points: vec![pt],
        };
    }

    let mut ds = vec![0.0_f64; m - 1];
    let mut sin_seg = vec![0.0_f64; m - 1];
    let mut paved_m = 0.0_f64;
    let mut track_m = 0.0_f64;
    let mut offroad_m = 0.0_f64;
    let mut min_clr = 99.0_f64;

    for i in 0..m - 1 {
        let d2 = (stations[i + 1].x - stations[i].x).hypot(stations[i + 1].y - stations[i].y);
        let dz = stations[i + 1].z - stations[i].z;
        let d3 = d2.hypot(dz).max(0.5);
        ds[i] = d3;
        sin_seg[i] = (dz / d3).clamp(-0.92, 0.92);
        match stations[i].road_cat {
            2 => paved_m += d3,
            1 => track_m += d3,
            _ => {
                offroad_m += d3;
                if i > 0 {
                    min_clr = min_clr.min(stations[i].clearance_m);
                }
            }
        }
    }
    if min_clr > 90.0 {
        min_clr = 8.0;
    }

    let mut v = vec![0.0_f64; m];
    v[0] = 0.0;
    for i in 1..m - 1 {
        let mut vmax = stations[i].v_cap_ms.max(1.4);
        if i >= 2 && i + 2 < m {
            let (ax, ay) = (stations[i - 2].x, stations[i - 2].y);
            let (bx, by) = (stations[i].x, stations[i].y);
            let (cx, cy) = (stations[i + 2].x, stations[i + 2].y);
            let ab = (bx - ax).hypot(by - ay);
            let bc = (cx - bx).hypot(cy - by);
            let ac = (cx - ax).hypot(cy - ay);
            if ab > 6.0 && bc > 6.0 && ac > 6.0 {
                let area2 = ((bx - ax) * (cy - ay) - (by - ay) * (cx - ax)).abs();
                let kappa = (2.0 * area2) / (ab * bc * ac);
                if kappa > 1e-4 {
                    let v_turn = ((dyn_p.a_lat_max * stations[i].mu_lat) / kappa).sqrt();
                    vmax = vmax.min(v_turn);
                }
            }
        }
        v[i] = vmax.max(1.4);
    }
    v[m - 1] = terminal_speed_ms;

    for i in (0..m - 1).rev() {
        let mu_b = match stations[i + 1].road_cat {
            2 => 1.0,
            1 => 0.78,
            _ => 0.65,
        };
        let a_brk = (dyn_p.a_brake_paved * mu_b + GRAVITY * sin_seg[i]).max(1.8);
        let v_allow = (v[i + 1] * v[i + 1] + 2.0 * a_brk * ds[i]).sqrt();
        if v_allow < v[i] {
            v[i] = v_allow;
        }
    }

    let k_drag = 0.5 * AIR_RHO * dyn_p.cda_m2;
    for i in 0..m - 1 {
        let rough = stations[i + 1].rough;
        let mu_r = 0.015
            + rough
                * if dyn_p.is_tankx {
                    0.24
                } else {
                    0.18 + 0.11 * dyn_p.terrain_coef
                };
        let vi = v[i].max(2.8);
        let f_trac = (dyn_p.mass_kg * dyn_p.a_trac_max).min(dyn_p.avail_power_w / vi);
        let f_res = dyn_p.mass_kg * GRAVITY * (sin_seg[i] + mu_r) + k_drag * vi * vi;
        let a_acc = ((f_trac - f_res) / dyn_p.mass_kg).max(0.38);
        let v_next = (v[i] * v[i] + 2.0 * a_acc * ds[i]).sqrt();
        if v_next < v[i + 1] {
            v[i + 1] = v_next;
        }
    }

    let mut t_cur = cold_start_s;
    let total_dist: f64 = ds.iter().sum();
    let mut peak_v = 0.0_f64;
    let mut next_minute = 60.0_f64;
    let mut phase_ticks = Vec::new();

    for i in 0..m - 1 {
        let v_avg = (0.5 * (v[i] + v[i + 1])).max(1.0);
        peak_v = peak_v.max(v[i + 1]);
        let dt = ds[i] / v_avg;
        while t_cur + dt >= next_minute {
            let frac = ((next_minute - t_cur) / dt.max(1e-6)).clamp(0.0, 1.0);
            let px = stations[i].x + frac * (stations[i + 1].x - stations[i].x);
            let py = stations[i].y + frac * (stations[i + 1].y - stations[i].y);
            phase_ticks.push(PhaseTick {
                time_s: next_minute as u32,
                label: format_mmss(next_minute),
                xy: [round1(px), round1(py)],
                speed_kmh: round1(v_avg * 3.6),
            });
            next_minute += 60.0;
        }
        t_cur += dt;
    }

    let mut poly = vec![[round1(stations[0].x), round1(stations[0].y)]];
    let mut acc = 0.0_f64;
    for i in 0..m - 1 {
        acc += ds[i];
        if acc >= 55.0 || i == m - 2 {
            poly.push([round1(stations[i + 1].x), round1(stations[i + 1].y)]);
            acc = 0.0;
        }
    }

    let surf_sum = (paved_m + track_m + offroad_m).max(1e-3);
    let roll_time = (t_cur - cold_start_s).max(0.5);

    IntegratedProfile {
        distance_m: round1(total_dist),
        paved_pct: round1(100.0 * paved_m / surf_sum),
        track_pct: round1(100.0 * track_m / surf_sum),
        offroad_pct: round1(100.0 * offroad_m / surf_sum),
        min_clearance_m: ((min_clr.max(0.0)) * 100.0).round() / 100.0,
        vehicle_halt_s: round1(t_cur),
        avg_speed_kmh: round1((total_dist / roll_time) * 3.6),
        peak_speed_kmh: round1(peak_v * 3.6),
        phase_ticks,
        decimated_points: poly,
    }
}

#[inline]
fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}
