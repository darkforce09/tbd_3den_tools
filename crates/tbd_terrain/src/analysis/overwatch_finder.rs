//! Pure hull-down reverse-slope and cover-concealed overwatch finder (`terrain.find_overwatch`).

use crate::analysis::raycast_3d::{raycast_3d, round2};
use crate::world::TerrainWorld;
use tbd_protocol::messages::terrain::{
    FindOverwatchRequest, FindOverwatchResponse, ObstacleCategory, OverwatchPosition,
};

/// Scans an annulus around `req.target_xy` purely on `world` to find and rank overwatch positions.
pub fn find_overwatch(world: &TerrainWorld, req: &FindOverwatchRequest) -> FindOverwatchResponse {
    let min_r = req.min_range_m.clamp(50.0, 3000.0);
    let max_r = req.max_range_m.clamp(min_r + 50.0, 3500.0);
    let tx = req.target_xy[0];
    let ty = req.target_xy[1];
    let top_k = req.top_k.clamp(1, 25);

    let tz = world.elev_at(tx, ty);
    let wsize = world.world_size_m();
    let aimpoints = [
        ([tx, ty], req.target_h_agl),
        ([tx + 55.0, ty], req.target_h_agl + 0.4),
        ([tx - 55.0, ty], req.target_h_agl + 0.4),
        ([tx, ty + 55.0], req.target_h_agl + 0.4),
        ([tx, ty - 55.0], req.target_h_agl + 0.4),
    ];

    let step = ((max_r - min_r) / 18.0).max(32.0);
    let n_steps = ((2.0 * max_r) / step).ceil() as usize + 1;
    let obs = world.obstacles();
    let mut candidates: Vec<OverwatchPosition> = Vec::new();

    for iy in 0..n_steps {
        let cy = (ty - max_r) + (iy as f64) * step;
        if wsize > 0.0 && (cy < 20.0 || cy > wsize - 20.0) {
            continue;
        }
        for ix in 0..n_steps {
            let cx = (tx - max_r) + (ix as f64) * step;
            if wsize > 0.0 && (cx < 20.0 || cx > wsize - 20.0) {
                continue;
            }
            let dist = (cx - tx).hypot(cy - ty);
            if dist < min_r || dist > max_r {
                continue;
            }
            if world.surface_at(cx, cy).is_water {
                continue;
            }
            let cz = world.elev_at(cx, cy);
            let elev_adv = cz - tz;
            if elev_adv < -25.0 {
                continue;
            }
            let (_, slope_deg) = world.normal_and_slope(cx, cy);
            if slope_deg > 24.0 {
                continue;
            }

            let gcx = (cx / 64.0).floor() as i32;
            let gcy = (cy / 64.0).floor() as i32;
            let mut inside_solid = false;
            let mut blds = 0_usize;
            let mut trees = 0_usize;
            let mut walls = 0_usize;
            for dy in -1..=1 {
                for dx in -1..=1 {
                    for &raw_idx in obs.cell_indices(gcx + dx, gcy + dy) {
                        let idx = raw_idx as usize;
                        let cat = obs.category[idx];
                        let d = (obs.pos_x[idx] - cx).hypot(obs.pos_y[idx] - cy);
                        if matches!(
                            cat,
                            ObstacleCategory::Building
                                | ObstacleCategory::Wall
                                | ObstacleCategory::Rock
                                | ObstacleCategory::Pond
                        ) && d < obs.phys_radius_m[idx] + 0.6
                        {
                            inside_solid = true;
                            break;
                        }
                        if d <= 25.0 {
                            match cat {
                                ObstacleCategory::Building => blds += 1,
                                ObstacleCategory::Tree => trees += 1,
                                ObstacleCategory::Wall | ObstacleCategory::Rock => walls += 1,
                                _ => {}
                            }
                        }
                    }
                }
            }
            if inside_solid {
                continue;
            }

            let mut hard_vis = 0_usize;
            let mut foliage_vis = 0_usize;
            let mut best_clr = 0.0_f64;
            for &(ap, ah) in &aimpoints {
                let hard = raycast_3d(world, [cx, cy], req.observer_h_agl, ap, ah, false);
                if hard.clear {
                    hard_vis += 1;
                    best_clr = best_clr.max(hard.min_terrain_clearance_m);
                    let soft = raycast_3d(world, [cx, cy], req.observer_h_agl, ap, ah, true);
                    if soft.clear {
                        foliage_vis += 1;
                    }
                }
            }
            if hard_vis == 0 {
                continue;
            }

            let ux = (cx - tx) / dist;
            let uy = (cy - ty) / dist;
            let back_z = world.elev_at(cx + ux * 20.0, cy + uy * 20.0);
            let hull_down = back_z < cz - 0.6;

            let cover_bonus = (trees.min(8) as f64) * 1.8
                + (blds.min(3) as f64) * 4.5
                + (walls.min(4) as f64) * 2.5;
            let score = (hard_vis as f64) * 8.0
                + (foliage_vis as f64) * 14.0
                + elev_adv * 1.1
                + cover_bonus
                + if hull_down { 10.0 } else { 0.0 }
                + best_clr.clamp(0.0, 8.0);
            let bearing = (tx - cx).atan2(ty - cy).to_degrees().rem_euclid(360.0);

            candidates.push(OverwatchPosition {
                pos_xy_asl: [round2(cx), round2(cy), round2(cz)],
                range_m: round2(dist),
                bearing_to_target_deg: round2(bearing),
                hard_los_aimpoints: hard_vis,
                foliage_clear_aimpoints: foliage_vis,
                elev_advantage_m: round2(elev_adv),
                slope_deg: round2(slope_deg),
                hull_down_reverse_slope: hull_down,
                buildings_25m: blds,
                trees_25m: trees,
                walls_rocks_25m: walls,
                score: round2(score),
            });
        }
    }

    let total_eval = candidates.len();
    candidates.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut picked: Vec<OverwatchPosition> = Vec::with_capacity(top_k);
    for cand in candidates {
        if picked.iter().all(|p| {
            (p.pos_xy_asl[0] - cand.pos_xy_asl[0]).hypot(p.pos_xy_asl[1] - cand.pos_xy_asl[1])
                >= 120.0
        }) {
            picked.push(cand);
            if picked.len() >= top_k {
                break;
            }
        }
    }

    FindOverwatchResponse {
        target_xy_asl: [round2(tx), round2(ty), round2(tz)],
        candidates_evaluated: total_eval,
        positions: picked,
    }
}
