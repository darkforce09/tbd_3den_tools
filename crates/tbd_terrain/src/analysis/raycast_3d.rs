//! 3D split-quad terrain + SoA obstacle cylinder raycaster.

use crate::world::TerrainWorld;
use tbd_protocol::messages::terrain::{LosRayResult, ObstacleCategory};

/// Evaluates a single 3D sightline against `world` (split-quad terrain + SoA 3D obstacle cylinders).
pub fn raycast_3d(
    world: &TerrainWorld,
    from_xy: [f64; 2],
    obs_h_agl: f64,
    to_xy: [f64; 2],
    tgt_h_agl: f64,
    include_trees: bool,
) -> LosRayResult {
    let z1 = world.elev_at(from_xy[0], from_xy[1]) + obs_h_agl;
    let z2 = world.elev_at(to_xy[0], to_xy[1]) + tgt_h_agl;
    let vx = to_xy[0] - from_xy[0];
    let vy = to_xy[1] - from_xy[1];
    let vz = z2 - z1;
    let dist_2d = vx.hypot(vy);
    let dist_3d = dist_2d.hypot(vz);

    let mut res = LosRayResult {
        from_xy_asl: [round2(from_xy[0]), round2(from_xy[1]), round2(z1)],
        to_xy_asl: [round2(to_xy[0]), round2(to_xy[1]), round2(z2)],
        clear: true,
        visibility: 1.0,
        distance_2d_m: round2(dist_2d),
        distance_3d_m: round2(dist_3d),
        min_terrain_clearance_m: 9999.0,
        blocker_type: "none".to_string(),
        blocker_name: String::new(),
        hit_pos_asl: [round2(to_xy[0]), round2(to_xy[1]), round2(z2)],
        source: "rust_cache".to_string(),
    };

    if dist_2d < 0.5 {
        res.min_terrain_clearance_m = obs_h_agl.min(tgt_h_agl);
        return res;
    }

    let mut best_t = 1.0_f64;

    // 1. Terrain ray march every 1.8m.
    let steps = ((dist_2d / 1.8).ceil() as usize).max(2);
    for i in 1..steps {
        let t = (i as f64) / (steps as f64);
        let sx = from_xy[0] + t * vx;
        let sy = from_xy[1] + t * vy;
        let sz = z1 + t * vz;
        let terr = world.elev_at(sx, sy);
        let clr = sz - terr;
        if clr < res.min_terrain_clearance_m {
            res.min_terrain_clearance_m = round2(clr);
        }
        if clr < 0.0 {
            best_t = t;
            res.clear = false;
            res.visibility = 0.0;
            res.blocker_type = "terrain".to_string();
            res.hit_pos_asl = [round2(sx), round2(sy), round2(terr)];
            break;
        }
    }

    // 2. Traverse 64m spatial hash cells along the segment using SoA obstacle arrays.
    let obs = world.obstacles();
    let cell_steps = ((dist_2d / 24.0).ceil() as usize) + 1;
    let mut last_cell = (i32::MIN, i32::MIN);
    for s in 0..=cell_steps {
        let t_s = (s as f64) / (cell_steps as f64);
        if t_s > best_t {
            break;
        }
        let cx = ((from_xy[0] + t_s * vx) / 64.0).floor() as i32;
        let cy = ((from_xy[1] + t_s * vy) / 64.0).floor() as i32;
        if (cx, cy) == last_cell {
            continue;
        }
        last_cell = (cx, cy);

        for dy in -1..=1 {
            for dx in -1..=1 {
                for &raw_idx in obs.cell_indices(cx + dx, cy + dy) {
                    let idx = raw_idx as usize;
                    let cat = obs.category[idx];
                    if !blocks_los(cat, include_trees) {
                        continue;
                    }
                    let ox = obs.pos_x[idx];
                    let oy = obs.pos_y[idx];
                    let orad = obs.radius_m[idx];
                    let d1_sq = (ox - from_xy[0]).powi(2) + (oy - from_xy[1]).powi(2);
                    let d2_sq = (ox - to_xy[0]).powi(2) + (oy - to_xy[1]).powi(2);
                    let excl = orad * orad * 0.6;
                    if d1_sq < excl || d2_sq < excl {
                        continue;
                    }

                    let oz_terr = world.elev_at(ox, oy);
                    let base_z = obs.pos_z[idx].min(oz_terr);
                    if let Some(thit) = ray_cylinder_hit(
                        from_xy[0],
                        from_xy[1],
                        z1,
                        vx,
                        vy,
                        vz,
                        ox,
                        oy,
                        base_z,
                        orad,
                        obs.height_m[idx],
                    ) && thit < best_t
                    {
                        best_t = thit;
                        res.clear = false;
                        res.visibility = 0.0;
                        res.blocker_type = category_label(cat).to_string();
                        res.blocker_name = obs.name(idx).to_string();
                        res.hit_pos_asl = [
                            round2(from_xy[0] + thit * vx),
                            round2(from_xy[1] + thit * vy),
                            round2(z1 + thit * vz),
                        ];
                    }
                }
            }
        }
    }

    if res.min_terrain_clearance_m > 9000.0 {
        res.min_terrain_clearance_m = round2(obs_h_agl.min(tgt_h_agl));
    }
    res
}

fn blocks_los(cat: ObstacleCategory, include_trees: bool) -> bool {
    match cat {
        ObstacleCategory::Building
        | ObstacleCategory::Wall
        | ObstacleCategory::Rock
        | ObstacleCategory::MissionObject => true,
        ObstacleCategory::Tree | ObstacleCategory::Bush => include_trees,
        _ => false,
    }
}

fn category_label(cat: ObstacleCategory) -> &'static str {
    match cat {
        ObstacleCategory::Building => "building",
        ObstacleCategory::Wall => "wall",
        ObstacleCategory::Rock => "rock",
        ObstacleCategory::Tree => "tree",
        ObstacleCategory::Bush => "bush",
        ObstacleCategory::MissionObject => "mission_object",
        _ => "object",
    }
}

#[allow(clippy::too_many_arguments)]
fn ray_cylinder_hit(
    x1: f64,
    y1: f64,
    z1: f64,
    vx: f64,
    vy: f64,
    vz: f64,
    ox: f64,
    oy: f64,
    oz_base: f64,
    orad: f64,
    oheight: f64,
) -> Option<f64> {
    let wx = ox - x1;
    let wy = oy - y1;
    let vx2y2 = vx * vx + vy * vy;
    if vx2y2 < 1e-6 {
        return None;
    }
    let t_closest = (wx * vx + wy * vy) / vx2y2;
    if !(0.0..=1.0).contains(&t_closest) {
        return None;
    }
    let px = x1 + t_closest * vx - ox;
    let py = y1 + t_closest * vy - oy;
    let d2 = px * px + py * py;
    if d2 > orad * orad {
        return None;
    }

    let half_chord = (orad * orad - d2).sqrt() / vx2y2.sqrt();
    let t_enter = (t_closest - half_chord).max(0.002);
    let t_exit = (t_closest + half_chord).min(0.998);
    if t_enter > t_exit {
        return None;
    }

    let z_enter = z1 + t_enter * vz;
    let z_exit = z1 + t_exit * vz;
    let z_min = z_enter.min(z_exit);
    let z_max = z_enter.max(z_exit);
    if z_max < oz_base - 1.0 || z_min > oz_base + oheight {
        return None;
    }

    Some(t_enter)
}

#[inline]
pub(crate) fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}
