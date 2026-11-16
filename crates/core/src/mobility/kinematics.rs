//! Dynamic `CfgVehicles` physics derivation, Newtonian power-grade speed equilibrium,
//! Menger curvature estimation, and coupled forward-backward velocity profile integration.

use crate::bridge::BridgeCoordinator;
use serde_json::json;
use std::time::Duration;
use tbd_protocol::subsystems::mobility::{PhaseTick, VehiclePhysicsSpec};
use tbd_protocol::subsystems::terrain::SurfaceClassPhysics;

/// Standard gravitational acceleration ($9.80665\text{ m/s}^2$).
pub const GRAVITY: f64 = 9.80665;

/// Sea-level air density ($1.225\text{ kg/m}^3$).
pub const AIR_RHO: f64 = 1.225;

/// Derived internal dynamics parameters computed from [`VehiclePhysicsSpec`].
#[derive(Debug, Clone)]
pub struct DerivedDynamics {
    /// Max road speed in m/s.
    pub max_speed_ms: f64,
    /// Drivetrain wheel/track available power in Watts (`0.72 * engine_power_kw * 1000`).
    pub avail_power_w: f64,
    /// Combat mass in kg.
    pub mass_kg: f64,
    /// Off-road terrain resistance coefficient.
    pub terrain_coef: f64,
    /// Aerodynamic drag area $C_d A$ in $\text{m}^2$.
    pub cda_m2: f64,
    /// Maximum lateral cornering acceleration on dry asphalt in $\text{m/s}^2$.
    pub a_lat_max: f64,
    /// Peak low-speed longitudinal tractive acceleration in $\text{m/s}^2$.
    pub a_trac_max: f64,
    /// Comfortable tactical braking deceleration on dry asphalt in $\text{m/s}^2$.
    pub a_brake_paved: f64,
    /// Maximum suspension vertical acceleration before pitch/bottom-out speed capping in $\text{m/s}^2$.
    pub a_vert_max: f64,
    /// Required obstacle clearance radius in meters from vehicle centerline.
    pub veh_radius_m: f64,
    /// Required tree-trunk clearance radius in meters.
    pub tree_radius_req_m: f64,
    /// Maximum climb angle off-road in degrees.
    pub max_climb_deg: f64,
    /// Maximum side-slope tangent before rollover speed penalty/exclusion.
    pub max_side_slope_tan: f64,
    /// `true` for tracked `tankx` simulation.
    pub is_tankx: bool,
    /// `true` when amphibious on water.
    pub amphibious: bool,
    /// `true` when mass/tracks allow crushing bushes and light wooden fences.
    pub can_crush_light: bool,
}

impl DerivedDynamics {
    /// Derives continuous Newtonian & Arma 3 PhysX parameters from any [`VehiclePhysicsSpec`].
    pub fn from_spec(spec: &VehiclePhysicsSpec) -> Self {
        let sim = spec.simulation.to_ascii_lowercase();
        let is_tankx = sim.contains("tank");
        let mass = spec.mass_kg.max(120.0);
        let max_v_ms = (spec.max_speed_kmh.max(12.0)) / 3.6;
        let power_kw = if spec.engine_power_kw > 5.0 {
            spec.engine_power_kw
        } else {
            // Estimate power from mass & maxSpeed when config omits enginePower.
            (mass / 1000.0) * 16.5
        };

        let half_w = (spec.hull_width_m * 0.5).clamp(0.45, 3.2);
        let is_narrow = spec.hull_width_m < 1.35 || mass < 650.0;
        let frontal_area = (spec.hull_width_m * spec.hull_height_m * 0.82).clamp(0.55, 8.5);
        let cd = if is_narrow {
            0.65
        } else if is_tankx || mass > 8000.0 {
            0.78
        } else {
            0.46
        };

        let a_lat_max = if is_narrow {
            5.6
        } else if is_tankx {
            4.2
        } else if mass > 8000.0 {
            3.5
        } else {
            4.9
        };

        let torque_boost = if spec.peak_torque_nm > 100.0 {
            (spec.peak_torque_nm / (mass * 0.12)).clamp(2.4, 5.8)
        } else if is_narrow {
            5.5
        } else if mass > 9000.0 {
            2.9
        } else {
            4.5
        };

        let a_vert_max = if is_narrow {
            6.2
        } else if is_tankx {
            5.8
        } else if mass >= 8000.0 || spec.terrain_coef >= 2.5 {
            3.7
        } else {
            5.2
        };

        let tcoef = if is_tankx {
            0.0
        } else {
            spec.terrain_coef.clamp(0.2, 4.5)
        };

        Self {
            max_speed_ms: max_v_ms,
            avail_power_w: 0.72 * power_kw * 1000.0,
            mass_kg: mass,
            terrain_coef: tcoef,
            cda_m2: frontal_area * cd,
            a_lat_max,
            a_trac_max: torque_boost,
            a_brake_paved: if mass > 9000.0 { 4.8 } else { 6.2 },
            a_vert_max,
            veh_radius_m: half_w,
            tree_radius_req_m: (half_w * 0.86).max(0.55),
            max_climb_deg: if is_tankx {
                29.5
            } else if tcoef <= 1.5 {
                26.5
            } else {
                23.5
            },
            max_side_slope_tan: if is_tankx {
                0.48
            } else if tcoef <= 1.5 {
                0.41
            } else {
                0.34
            },
            is_tankx,
            amphibious: spec.amphibious,
            can_crush_light: is_tankx || mass >= 1600.0,
        }
    }
}

/// Formats elapsed seconds into `"T+MM:SS"`.
pub fn format_mmss(seconds: f64) -> String {
    let s = seconds.max(0.0).round() as u64;
    format!("T+{:02}:{:02}", s / 60, s % 60)
}

/// Resolves [`VehiclePhysicsSpec`] from an explicit override, cached `CfgVehicles` entry,
/// live 3DEN `inspect_vehicle` query, or class-name heuristic fallback when offline.
pub fn resolve_vehicle_spec(
    coordinator: &BridgeCoordinator,
    class_name: &str,
    override_spec: Option<&VehiclePhysicsSpec>,
) -> VehiclePhysicsSpec {
    if let Some(ov) = override_spec {
        return ov.clone();
    }
    let clean = if class_name.trim().is_empty() {
        "B_MRAP_01_F"
    } else {
        class_name.trim()
    };

    if let Some(cached) = coordinator.get_cached_vehicle_spec(clean) {
        return cached;
    }

    if coordinator.is_eden_live() {
        if let Ok(val) = coordinator.call_sqf(
            "vehicle_spec",
            json!({ "class_name": clean }),
            Duration::from_secs(6),
        ) {
            if let Ok(spec) = serde_json::from_value::<VehiclePhysicsSpec>(val) {
                coordinator.cache_vehicle_spec(spec.clone());
                return spec;
            }
        }
    }

    fallback_spec_from_classname(clean)
}

/// Evaluates dismounted infantry speed in m/s accounting for gear weight, grade, and forest cover.
pub fn eval_infantry_speed_ms(
    gear_kg: f64,
    sin_theta: f64,
    is_forest: bool,
    assault_dash: bool,
) -> f64 {
    let load_pen = (1.0 - 0.0125 * (gear_kg - 14.0).max(0.0)).max(0.70);
    let v0 = (if assault_dash { 5.05 } else { 4.30 }) * load_pen;
    let f_grade = if sin_theta > 0.0 {
        (1.0 - 3.05 * sin_theta).max(0.38)
    } else if sin_theta >= -0.14 {
        (1.0 - 0.40 * sin_theta).min(1.06)
    } else {
        (1.05 - 2.2 * (-sin_theta - 0.14)).max(0.50)
    };
    let f_surf = if is_forest { 0.86 } else { 0.96 };
    (v0 * f_grade * f_surf).max(0.9)
}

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

    // Menger curvature over +-2 stations.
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

    // Backward braking envelope: v[i]^2 <= v[i+1]^2 + 2 * a_brake * ds[i].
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

    // Forward power-limited acceleration envelope: v[i+1]^2 <= v[i]^2 + 2 * a_acc * ds[i].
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

/// Evaluates steady-state directional speed (m/s) given surface, grade `sin_th`, vertical curvature,
/// side-slope tangent, obstacle margin, and crushable drag.
#[allow(clippy::too_many_arguments)]
pub fn steady_directional_speed_ms(
    dyn_p: &DerivedDynamics,
    surf: &SurfaceClassPhysics,
    is_road: bool,
    sin_th: f64,
    dz_dlat: f64,
    kappa_vert: f64,
    margin_m: f64,
    in_crushable: bool,
) -> f64 {
    let phi_surf = if dyn_p.is_tankx {
        if is_road {
            0.99
        } else {
            surf.max_speed_coef.min(0.92)
        }
    } else {
        let drag_pen = (1.0 - 2.15 * surf.rough * dyn_p.terrain_coef).max(0.22);
        drag_pen.min(surf.max_speed_coef)
    };
    let mut v_cap = dyn_p.max_speed_ms * phi_surf;

    if kappa_vert > 1e-4 {
        let v_susp = (dyn_p.a_vert_max / kappa_vert).sqrt();
        v_cap = v_cap.min(v_susp);
    }

    let abs_lat = dz_dlat.abs();
    if abs_lat > 0.12 {
        let side_f =
            (1.0 - 0.85 * ((abs_lat - 0.12) / (dyn_p.max_side_slope_tan + 0.05))).max(0.30);
        v_cap *= side_f;
    }

    if !is_road && margin_m < 3.5 {
        let sq = 0.28 + 0.72 * (margin_m / 3.5).max(0.0);
        v_cap *= sq;
    }

    if in_crushable && !is_road {
        v_cap *= if dyn_p.is_tankx {
            0.86
        } else if dyn_p.can_crush_light {
            0.72
        } else {
            0.48
        };
    }

    let mu_roll = 0.015
        + surf.rough
            * if dyn_p.is_tankx {
                0.24
            } else {
                0.18 + 0.11 * dyn_p.terrain_coef
            };
    let cos_th = (1.0 - sin_th * sin_th).max(0.02).sqrt();
    let f_grav = dyn_p.mass_kg * GRAVITY * (sin_th + mu_roll * cos_th);
    let k_drag = 0.5 * AIR_RHO * dyn_p.cda_m2;

    if f_grav > 0.0 || sin_th > -0.02 {
        if f_grav * v_cap + k_drag * v_cap.powi(3) > dyn_p.avail_power_w {
            let mut lo = 1.1_f64;
            let mut hi = v_cap.max(1.1);
            for _ in 0..10 {
                let mid = 0.5 * (lo + hi);
                if f_grav * mid + k_drag * mid.powi(3) <= dyn_p.avail_power_w {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            v_cap = lo;
        }
    } else if -sin_th > 0.09 {
        let df = (1.0 - 2.0 * (-sin_th - 0.09)).max(0.42);
        v_cap *= df;
    }

    v_cap.max(1.1)
}

fn fallback_spec_from_classname(class_name: &str) -> VehiclePhysicsSpec {
    let low = class_name.to_ascii_lowercase();
    if low.contains("soldier")
        || low.contains("rifleman")
        || low.contains("infantry")
        || low == "foot"
    {
        return VehiclePhysicsSpec {
            class_name: class_name.to_string(),
            display_name: class_name.to_string(),
            simulation: "soldier".to_string(),
            max_speed_kmh: 18.0,
            engine_power_kw: 0.5,
            peak_torque_nm: 0.0,
            mass_kg: 95.0,
            terrain_coef: 1.0,
            hull_width_m: 0.6,
            hull_length_m: 0.6,
            hull_height_m: 1.8,
            rotor_radius_m: 0.0,
            amphibious: true,
            crew_seats: 1,
            cargo_seats: 0,
        };
    }
    if low.contains("heli") || low.contains("nh90") || low.contains("mi8") || low.contains("uh60") {
        return VehiclePhysicsSpec {
            class_name: class_name.to_string(),
            display_name: class_name.to_string(),
            simulation: "helicopterrtd".to_string(),
            max_speed_kmh: 270.0,
            engine_power_kw: 2400.0,
            peak_torque_nm: 0.0,
            mass_kg: 8500.0,
            terrain_coef: 0.0,
            hull_width_m: 4.2,
            hull_length_m: 16.5,
            hull_height_m: 4.5,
            rotor_radius_m: 8.2,
            amphibious: false,
            crew_seats: 2,
            cargo_seats: 14,
        };
    }
    if low.contains("tank") || low.contains("bmp") || low.contains("m2a") || low.contains("t72") {
        return VehiclePhysicsSpec {
            class_name: class_name.to_string(),
            display_name: class_name.to_string(),
            simulation: "tankx".to_string(),
            max_speed_kmh: 65.0,
            engine_power_kw: 450.0,
            peak_torque_nm: 2200.0,
            mass_kg: 18_500.0,
            terrain_coef: 0.0,
            hull_width_m: 3.2,
            hull_length_m: 6.8,
            hull_height_m: 2.6,
            rotor_radius_m: 0.0,
            amphibious: low.contains("bmp"),
            crew_seats: 3,
            cargo_seats: 8,
        };
    }
    if low.contains("quad") || low.contains("bike") || low.contains("m1030") || low.contains("yava")
    {
        return VehiclePhysicsSpec {
            class_name: class_name.to_string(),
            display_name: class_name.to_string(),
            simulation: "carx".to_string(),
            max_speed_kmh: 110.0,
            engine_power_kw: 85.0,
            peak_torque_nm: 140.0,
            mass_kg: 450.0,
            terrain_coef: 1.4,
            hull_width_m: 1.1,
            hull_length_m: 2.2,
            hull_height_m: 1.3,
            rotor_radius_m: 0.0,
            amphibious: false,
            crew_seats: 1,
            cargo_seats: 1,
        };
    }
    if low.contains("truck")
        || low.contains("ural")
        || low.contains("t810")
        || low.contains("hemtt")
    {
        return VehiclePhysicsSpec {
            class_name: class_name.to_string(),
            display_name: class_name.to_string(),
            simulation: "carx".to_string(),
            max_speed_kmh: 92.0,
            engine_power_kw: 260.0,
            peak_torque_nm: 1350.0,
            mass_kg: 10_800.0,
            terrain_coef: 1.8,
            hull_width_m: 2.6,
            hull_length_m: 7.8,
            hull_height_m: 3.1,
            rotor_radius_m: 0.0,
            amphibious: false,
            crew_seats: 2,
            cargo_seats: 14,
        };
    }
    if low.contains("btr")
        || low.contains("apc")
        || low.contains("marshall")
        || low.contains("stryker")
    {
        return VehiclePhysicsSpec {
            class_name: class_name.to_string(),
            display_name: class_name.to_string(),
            simulation: "carx".to_string(),
            max_speed_kmh: 90.0,
            engine_power_kw: 240.0,
            peak_torque_nm: 1100.0,
            mass_kg: 15_200.0,
            terrain_coef: 1.2,
            hull_width_m: 2.9,
            hull_length_m: 7.6,
            hull_height_m: 2.5,
            rotor_radius_m: 0.0,
            amphibious: true,
            crew_seats: 3,
            cargo_seats: 9,
        };
    }

    // Default 4x4 tactical MRAP / offroad utility vehicle.
    VehiclePhysicsSpec {
        class_name: class_name.to_string(),
        display_name: class_name.to_string(),
        simulation: "carx".to_string(),
        max_speed_kmh: 135.0,
        engine_power_kw: 185.0,
        peak_torque_nm: 580.0,
        mass_kg: 3400.0,
        terrain_coef: 1.45,
        hull_width_m: 2.3,
        hull_length_m: 5.1,
        hull_height_m: 2.2,
        rotor_radius_m: 0.0,
        amphibious: false,
        crew_seats: 2,
        cargo_seats: 4,
    }
}

#[inline]
fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}
