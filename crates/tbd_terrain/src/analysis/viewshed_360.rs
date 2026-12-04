//! Pure 360-degree viewshed grid and 8-compass-sector visibility solver (`terrain.viewshed`).

use crate::analysis::raycast_3d::{raycast_3d, round2};
use crate::world::TerrainWorld;
use std::collections::BTreeMap;
use tbd_protocol::messages::terrain::{ViewshedRequest, ViewshedResponse};

/// Computes a 360-degree viewshed grid and 8-compass-sector breakdown purely from `world`.
pub fn compute_viewshed(world: &TerrainWorld, req: &ViewshedRequest) -> ViewshedResponse {
    let max_range = req.max_range_m.clamp(50.0, 3000.0);
    let step = req.step_m.clamp(8.0, 200.0);
    let ox = req.observer_xy[0];
    let oy = req.observer_xy[1];

    let dim = (((2.0 * max_range) / step).round() as usize + 1).clamp(5, 121);
    let eff_step = (2.0 * max_range) / ((dim - 1) as f64);
    let oz = world.elev_at(ox, oy) + req.observer_h_agl;
    let r2 = max_range * max_range;
    let wsize = world.world_size_m();

    let sector_names = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
    let mut sec_counts = [(0_usize, 0_usize); 8];
    let mut total_in_circle = 0_usize;
    let mut vis_in_circle = 0_usize;
    let mut grid_rows = Vec::with_capacity(dim);

    for iy in 0..dim {
        let dy = -max_range + (iy as f64) * eff_step;
        let ty = oy + dy;
        let mut row = Vec::with_capacity(dim);
        for ix in 0..dim {
            let dx = -max_range + (ix as f64) * eff_step;
            let tx = ox + dx;
            let d2 = dx * dx + dy * dy;
            if d2 > r2 || (wsize > 0.0 && (tx < 0.0 || ty < 0.0 || tx > wsize || ty > wsize)) {
                row.push(-1_i8);
                continue;
            }
            let los = raycast_3d(
                world,
                [ox, oy],
                req.observer_h_agl,
                [tx, ty],
                req.target_h_agl,
                req.include_trees,
            );
            row.push(if los.clear { 1_i8 } else { 0_i8 });

            if d2 >= 100.0 {
                total_in_circle += 1;
                let ang = dx.atan2(dy).to_degrees().rem_euclid(360.0);
                let sidx = (((ang + 22.5).rem_euclid(360.0)) / 45.0) as usize;
                sec_counts[sidx.min(7)].1 += 1;
                if los.clear {
                    vis_in_circle += 1;
                    sec_counts[sidx.min(7)].0 += 1;
                }
            }
        }
        grid_rows.push(row);
    }

    let mut sectors = BTreeMap::new();
    for (idx, &name) in sector_names.iter().enumerate() {
        let (vis, tot) = sec_counts[idx];
        let frac = if tot == 0 {
            0.0
        } else {
            ((vis as f64 / tot as f64) * 1000.0).round() / 1000.0
        };
        sectors.insert(name.to_string(), frac);
    }

    ViewshedResponse {
        observer_xy_asl: [round2(ox), round2(oy), round2(oz)],
        max_range_m: max_range,
        step_m: round2(eff_step),
        grid_dim: dim,
        visible_fraction: if total_in_circle == 0 {
            0.0
        } else {
            ((vis_in_circle as f64 / total_in_circle as f64) * 1000.0).round() / 1000.0
        },
        sectors,
        grid_rows,
    }
}
