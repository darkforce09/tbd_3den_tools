//! Derived Newtonian & Arma 3 PhysX parameters, steady-state directional speed equilibrium,
//! and dismounted infantry movement speed.

use tbd_protocol::messages::mobility::VehiclePhysicsSpec;
use tbd_protocol::messages::terrain::SurfaceClassPhysics;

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
        let max_v_ms = spec.max_speed_kmh.max(12.0) / 3.6;
        let power_kw = if spec.engine_power_kw > 5.0 {
            spec.engine_power_kw
        } else {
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
