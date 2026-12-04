//! Directional speed evaluation, segment travel cost integration, and exact cylinder obstacle clearance.

use crate::ground_routing::corridor_field::{
    CorridorField, FLAG_BRIDGE, FLAG_CRUSH, FLAG_WATER, RCODE_MAIN, RCODE_NONE, RCODE_ROAD,
};
use crate::kinematics::{DerivedDynamics, steady_directional_speed_ms};
use tbd_protocol::messages::mobility::RouteMode;
use tbd_protocol::messages::terrain::{ObstacleCategory, SurfaceClassPhysics};
use tbd_terrain::TerrainWorld;

/// Integrates directional travel cost along a straight segment from `p1` to `p2`.
pub(crate) fn segment_travel_cost(
    world: &TerrainWorld,
    field: &CorridorField,
    dyn_p: &DerivedDynamics,
    mode: RouteMode,
    threat_origins: &[[f64; 2]],
    p1: [f64; 2],
    p2: [f64; 2],
) -> Option<f64> {
    let dx = p2[0] - p1[0];
    let dy = p2[1] - p1[1];
    let d2d = dx.hypot(dy);
    if d2d < 0.2 {
        return Some(0.0);
    }
    let ux = dx / d2d;
    let uy = dy / d2d;
    let substep = (field.ob_step * 0.65).max(2.4);
    let steps = ((d2d / substep).ceil() as usize).max(1);
    let step_2d = d2d / (steps as f64);
    let mut total = 0.0_f64;

    for s in 1..=steps {
        let f = ((s as f64) - 0.5) / (steps as f64);
        let sx = p1[0] + f * dx;
        let sy = p1[1] + f * dy;
        let (v, mult, _, _, _) = eval_point_speed(
            world,
            field,
            dyn_p,
            mode,
            threat_origins,
            sx,
            sy,
            ux,
            uy,
            true,
        )?;
        let z_f = world.elev_at(sx + 3.0 * ux, sy + 3.0 * uy);
        let z_b = world.elev_at(sx - 3.0 * ux, sy - 3.0 * uy);
        let dz_ds = (z_f - z_b) / 6.0;
        let cos_th = (1.0 / (1.0 + dz_ds * dz_ds)).max(0.04).sqrt();
        let ds_3d = step_2d / cos_th;
        total += (ds_3d / v) * mult;
    }

    Some(total)
}

/// Evaluates directional speed cap, mode multiplier, obstacle margin, surface physics, and road category.
#[allow(clippy::too_many_arguments)]
pub(crate) fn eval_point_speed(
    world: &TerrainWorld,
    field: &CorridorField,
    dyn_p: &DerivedDynamics,
    mode: RouteMode,
    threat_origins: &[[f64; 2]],
    x: f64,
    y: f64,
    ux: f64,
    uy: f64,
    exact_check: bool,
) -> Option<(f64, f64, f64, SurfaceClassPhysics, u8)> {
    let (d_hard, d_tree, rc, fl, exposure) = field.sample(x, y);

    if (fl & FLAG_WATER) != 0 && (fl & FLAG_BRIDGE) == 0 {
        if !dyn_p.amphibious {
            return None;
        }
        return Some((
            2.65,
            1.0,
            5.0,
            SurfaceClassPhysics {
                name: "water".into(),
                rough: 0.25,
                max_speed_coef: 0.25,
                mu_lat: 0.50,
                is_water: true,
            },
            0,
        ));
    }

    let on_road = rc != RCODE_NONE && mode != RouteMode::Offroad;
    let mut margin = (d_hard - dyn_p.veh_radius_m).min(d_tree - (dyn_p.tree_radius_req_m - 0.35));

    if !on_road {
        if margin <= 0.0 {
            return None;
        }
        if exact_check && margin < 2.2 {
            let ex = exact_cylinder_clearance(world, dyn_p, x, y);
            if ex <= 0.0 {
                return None;
            }
            margin = margin.min(ex);
        }
    } else {
        margin = margin.max(0.8);
    }

    let chord = 6.0;
    let z_c = world.elev_at(x, y);
    let z_f = world.elev_at(x + chord * ux, y + chord * uy);
    let z_b = world.elev_at(x - chord * ux, y - chord * uy);
    let z_r = world.elev_at(x + chord * uy, y - chord * ux);
    let z_l = world.elev_at(x - chord * uy, y + chord * ux);

    let dz_ds = (z_f - z_b) / (2.0 * chord);
    let dz_dlat = (z_r - z_l) / (2.0 * chord);
    let sin_th = dz_ds / (1.0 + dz_ds * dz_ds).sqrt();
    let climb_deg = sin_th.abs().min(0.98).asin().to_degrees();

    if !on_road && climb_deg > dyn_p.max_climb_deg {
        return None;
    }
    if !on_road && dz_dlat.abs() > dyn_p.max_side_slope_tan * 1.25 {
        return None;
    }

    let mut kappa_vert = (z_f - 2.0 * z_c + z_b).abs() / (chord * chord);
    if on_road {
        kappa_vert *= if (fl & FLAG_BRIDGE) != 0 { 0.05 } else { 0.30 };
    }

    let (surf, road_cat) = if on_road {
        match rc {
            RCODE_MAIN => (
                SurfaceClassPhysics {
                    name: "main_road".into(),
                    rough: 0.004,
                    max_speed_coef: 1.00,
                    mu_lat: 1.00,
                    is_water: false,
                },
                2_u8,
            ),
            RCODE_ROAD => (
                SurfaceClassPhysics {
                    name: "road".into(),
                    rough: 0.012,
                    max_speed_coef: 0.98,
                    mu_lat: 0.96,
                    is_water: false,
                },
                2_u8,
            ),
            _ => (
                SurfaceClassPhysics {
                    name: "track".into(),
                    rough: 0.048,
                    max_speed_coef: 0.92,
                    mu_lat: 0.82,
                    is_water: false,
                },
                1_u8,
            ),
        }
    } else {
        (world.surface_at(x, y), 0_u8)
    };

    let v_cap = steady_directional_speed_ms(
        dyn_p,
        &surf,
        on_road,
        sin_th,
        dz_dlat,
        kappa_vert,
        margin,
        (fl & FLAG_CRUSH) != 0,
    );

    let mut mult = 1.0_f64;
    match mode {
        RouteMode::Offroad => {
            if rc != RCODE_NONE && (fl & FLAG_BRIDGE) == 0 {
                mult = 1.55;
            }
        }
        RouteMode::Road => {
            if rc == RCODE_NONE {
                mult = 3.25;
            }
        }
        RouteMode::Tactical => {
            let mut threat_prox = 0.0_f64;
            for &[thx, thy] in threat_origins {
                let d = (x - thx).hypot(y - thy);
                if d < 4500.0 {
                    threat_prox = threat_prox.max(1.0 - d / 4500.0);
                }
            }
            mult += exposure * (0.35 + 1.15 * threat_prox);
        }
        RouteMode::Terrain => {}
    }

    Some((v_cap, mult, margin, surf, road_cat))
}

fn exact_cylinder_clearance(world: &TerrainWorld, dyn_p: &DerivedDynamics, x: f64, y: f64) -> f64 {
    let obs = world.obstacles();
    let cx = (x / 64.0).floor() as i32;
    let cy = (y / 64.0).floor() as i32;
    let mut min_margin = 25.0_f64;
    for dy in -1..=1 {
        for dx in -1..=1 {
            for &raw_idx in obs.cell_indices(cx + dx, cy + dy) {
                let idx = raw_idx as usize;
                let req = match obs.category[idx] {
                    ObstacleCategory::Building
                    | ObstacleCategory::Wall
                    | ObstacleCategory::Rock
                    | ObstacleCategory::Pole
                    | ObstacleCategory::MissionObject => {
                        obs.phys_radius_m[idx] + dyn_p.veh_radius_m
                    }
                    ObstacleCategory::Tree => obs.phys_radius_m[idx] + dyn_p.tree_radius_req_m,
                    ObstacleCategory::Bush | ObstacleCategory::Crushable
                        if !dyn_p.can_crush_light =>
                    {
                        0.65 + dyn_p.veh_radius_m * 0.5
                    }
                    _ => continue,
                };
                let d = (x - obs.pos_x[idx]).hypot(y - obs.pos_y[idx]);
                min_margin = min_margin.min(d - req);
            }
        }
    }
    min_margin
}
