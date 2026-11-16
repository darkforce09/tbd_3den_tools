//! 3D sightline raycaster (`terrain.check_los`), 360-degree viewshed (`terrain.viewshed`),
//! and hull-down reverse-slope overwatch finder (`terrain.find_overwatch`).

use crate::bridge::BridgeCoordinator;
use crate::terrain::store::{TerrainReadView, WorldTerrainStore};
use serde_json::json;
use std::collections::BTreeMap;
use std::time::Duration;
use tbd_protocol::subsystems::terrain::{
    CheckLosRequest, CheckLosResponse, FindOverwatchRequest, FindOverwatchResponse, LosRayQuery,
    LosRayResult, ObstacleCategory, OverwatchPosition, ViewshedRequest, ViewshedResponse,
};
use tbd_protocol::{ErrorCode, ProtocolError};

/// Evaluates single or batch 3D sightlines, fusing Rust split-quad + 3D cylinder raycasting
/// with live Arma 3 `lineIntersectsSurfaces` / `checkVisibility` when 3DEN is active.
pub fn execute_check_los(
    store: &WorldTerrainStore,
    coordinator: &BridgeCoordinator,
    req: CheckLosRequest,
) -> Result<CheckLosResponse, ProtocolError> {
    let queries: Vec<LosRayQuery> = if !req.rays.is_empty() {
        req.rays
    } else {
        let Some(from_xy) = req.from_xy else {
            return Err(ProtocolError::new(
                ErrorCode::InvalidArguments,
                "check_los requires either 'rays' or both 'from_xy' and 'to_xy'",
            ));
        };
        let Some(to_xy) = req.to_xy else {
            return Err(ProtocolError::new(
                ErrorCode::InvalidArguments,
                "check_los requires 'to_xy'",
            ));
        };
        vec![LosRayQuery {
            from_xy,
            to_xy,
            observer_h_agl: req.observer_h_agl,
            target_h_agl: req.target_h_agl,
        }]
    };

    if queries.is_empty() {
        return Ok(CheckLosResponse {
            results: Vec::new(),
        });
    }

    // Stream any uncached tiles covering the ray endpoints/corridor when corridor span is bounded.
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for q in &queries {
        min_x = min_x.min(q.from_xy[0]).min(q.to_xy[0]);
        min_y = min_y.min(q.from_xy[1]).min(q.to_xy[1]);
        max_x = max_x.max(q.from_xy[0]).max(q.to_xy[0]);
        max_y = max_y.max(q.from_xy[1]).max(q.to_xy[1]);
    }
    if (max_x - min_x) <= 4096.0 && (max_y - min_y) <= 4096.0 {
        let _ = store.ensure_bbox_loaded(coordinator, min_x, min_y, max_x, max_y);
    }

    let mut results: Vec<LosRayResult> = store.with_reader(|view| {
        queries
            .iter()
            .map(|q| {
                raycast_3d_view(
                    view,
                    q.from_xy,
                    q.observer_h_agl,
                    q.to_xy,
                    q.target_h_agl,
                    req.include_trees,
                )
            })
            .collect()
    });

    // When live 3DEN is active and batch is reasonable (<= 64 rays), fuse exact engine `.p3d` geometry LOD checks!
    if coordinator.is_eden_live() && queries.len() <= 64 {
        let sqf_rays: Vec<[f64; 6]> = queries
            .iter()
            .map(|q| {
                [
                    q.from_xy[0],
                    q.from_xy[1],
                    q.observer_h_agl,
                    q.to_xy[0],
                    q.to_xy[1],
                    q.target_h_agl,
                ]
            })
            .collect();
        if let Ok(eng) = coordinator.call_sqf(
            "check_los",
            json!({
                "rays": sqf_rays,
                "include_trees": req.include_trees
            }),
            Duration::from_secs(6),
        ) {
            if let Some(arr) = eng.get("results").and_then(|v| v.as_array()) {
                for (r_out, eng_item) in results.iter_mut().zip(arr.iter()) {
                    if let Some(clear) = eng_item.get("clear").and_then(|v| v.as_bool()) {
                        r_out.clear = clear;
                    }
                    if let Some(vis) = eng_item.get("visibility").and_then(|v| v.as_f64()) {
                        r_out.visibility = vis;
                    }
                    if let Some(bt) = eng_item.get("blocker_type").and_then(|v| v.as_str()) {
                        r_out.blocker_type = bt.to_string();
                    }
                    if let Some(bm) = eng_item.get("blocker_model").and_then(|v| v.as_str()) {
                        if !bm.is_empty() {
                            r_out.blocker_name = bm.to_string();
                        }
                    }
                    if let Some(hp) = eng_item.get("hit_pos_asl").and_then(|v| v.as_array()) {
                        if hp.len() >= 3 {
                            r_out.hit_pos_asl = [
                                hp[0].as_f64().unwrap_or(r_out.hit_pos_asl[0]),
                                hp[1].as_f64().unwrap_or(r_out.hit_pos_asl[1]),
                                hp[2].as_f64().unwrap_or(r_out.hit_pos_asl[2]),
                            ];
                        }
                    }
                    r_out.source = "engine_and_cache".to_string();
                }
            }
        }
    }

    Ok(CheckLosResponse { results })
}

/// Evaluates a single 3D sightline against `view` (terrain split-quads + 3D obstacle cylinders).
pub fn raycast_3d_view(
    view: &TerrainReadView<'_>,
    from_xy: [f64; 2],
    obs_h_agl: f64,
    to_xy: [f64; 2],
    tgt_h_agl: f64,
    include_trees: bool,
) -> LosRayResult {
    let z1 = view.elev_at(from_xy[0], from_xy[1]) + obs_h_agl;
    let z2 = view.elev_at(to_xy[0], to_xy[1]) + tgt_h_agl;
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
        let terr = view.elev_at(sx, sy);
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

    // 2. Spatial 64m cells along the segment up to `best_t`.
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
                for o in view.cell_obstacles(cx + dx, cy + dy) {
                    if !blocks_los(o.category, include_trees) {
                        continue;
                    }
                    let ox = o.pos_xy_asl[0];
                    let oy = o.pos_xy_asl[1];
                    let d1_sq = (ox - from_xy[0]).powi(2) + (oy - from_xy[1]).powi(2);
                    let d2_sq = (ox - to_xy[0]).powi(2) + (oy - to_xy[1]).powi(2);
                    let excl = o.radius_m * o.radius_m * 0.6;
                    if d1_sq < excl || d2_sq < excl {
                        continue;
                    }

                    let oz_terr = view.elev_at(ox, oy);
                    let base_z = o.pos_xy_asl[2].min(oz_terr);
                    if let Some(thit) = ray_cylinder_hit(
                        from_xy[0], from_xy[1], z1, vx, vy, vz, ox, oy, base_z, o.radius_m,
                        o.height_m,
                    ) {
                        if thit < best_t {
                            best_t = thit;
                            res.clear = false;
                            res.visibility = 0.0;
                            res.blocker_type = category_label(o.category).to_string();
                            res.blocker_name = o.name.clone();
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
    }

    if res.min_terrain_clearance_m > 9000.0 {
        res.min_terrain_clearance_m = round2(obs_h_agl.min(tgt_h_agl));
    }
    res
}

/// Computes a 360-degree viewshed grid and 8-compass-sector visibility breakdown.
pub fn execute_viewshed(
    store: &WorldTerrainStore,
    coordinator: &BridgeCoordinator,
    req: ViewshedRequest,
) -> Result<ViewshedResponse, ProtocolError> {
    let max_range = req.max_range_m.clamp(50.0, 3000.0);
    let step = req.step_m.clamp(8.0, 200.0);
    let ox = req.observer_xy[0];
    let oy = req.observer_xy[1];

    let _ = store.ensure_bbox_loaded(
        coordinator,
        ox - max_range,
        oy - max_range,
        ox + max_range,
        oy + max_range,
    );

    Ok(store.with_reader(|view| {
        let dim = (((2.0 * max_range) / step).round() as usize + 1).clamp(5, 121);
        let eff_step = (2.0 * max_range) / ((dim - 1) as f64);
        let oz = view.elev_at(ox, oy) + req.observer_h_agl;
        let r2 = max_range * max_range;
        let wsize = view.world_size_m();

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
                let los = raycast_3d_view(
                    view,
                    [ox, oy],
                    req.observer_h_agl,
                    [tx, ty],
                    req.target_h_agl,
                    req.include_trees,
                );
                let v = if los.clear { 1_i8 } else { 0_i8 };
                row.push(v);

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
    }))
}

/// Scans an annulus around `req.target_xy` to find and rank hull-down reverse-slope
/// and cover-concealed overwatch positions.
pub fn execute_find_overwatch(
    store: &WorldTerrainStore,
    coordinator: &BridgeCoordinator,
    req: FindOverwatchRequest,
) -> Result<FindOverwatchResponse, ProtocolError> {
    let min_r = req.min_range_m.clamp(50.0, 3000.0);
    let max_r = req.max_range_m.clamp(min_r + 50.0, 3500.0);
    let tx = req.target_xy[0];
    let ty = req.target_xy[1];
    let top_k = req.top_k.clamp(1, 25);

    let _ = store.ensure_bbox_loaded(coordinator, tx - max_r, ty - max_r, tx + max_r, ty + max_r);

    let (tz, total_eval, picked) = store.with_reader(|view| {
        let tz = view.elev_at(tx, ty);
        let wsize = view.world_size_m();
        let aimpoints = [
            ([tx, ty], req.target_h_agl),
            ([tx + 55.0, ty], req.target_h_agl + 0.4),
            ([tx - 55.0, ty], req.target_h_agl + 0.4),
            ([tx, ty + 55.0], req.target_h_agl + 0.4),
            ([tx, ty - 55.0], req.target_h_agl + 0.4),
        ];

        let step = ((max_r - min_r) / 18.0).max(32.0);
        let n_steps = ((2.0 * max_r) / step).ceil() as usize + 1;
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
                if view.surface_at(cx, cy).is_water {
                    continue;
                }
                let cz = view.elev_at(cx, cy);
                let elev_adv = cz - tz;
                if elev_adv < -25.0 {
                    continue;
                }
                let (_, slope_deg) = view.normal_and_slope(cx, cy);
                if slope_deg > 24.0 {
                    continue;
                }

                // Inspect local 25m cover and ensure observer isn't inside solid building/rock geometry.
                let gcx = (cx / 64.0).floor() as i32;
                let gcy = (cy / 64.0).floor() as i32;
                let mut inside_solid = false;
                let mut blds = 0_usize;
                let mut trees = 0_usize;
                let mut walls = 0_usize;
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        for o in view.cell_obstacles(gcx + dx, gcy + dy) {
                            let d = (o.pos_xy_asl[0] - cx).hypot(o.pos_xy_asl[1] - cy);
                            if matches!(
                                o.category,
                                ObstacleCategory::Building
                                    | ObstacleCategory::Wall
                                    | ObstacleCategory::Rock
                                    | ObstacleCategory::Pond
                            ) && d < o.phys_radius_m + 0.6
                            {
                                inside_solid = true;
                                break;
                            }
                            if d <= 25.0 {
                                match o.category {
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
                    let hard = raycast_3d_view(view, [cx, cy], req.observer_h_agl, ap, ah, false);
                    if hard.clear {
                        hard_vis += 1;
                        best_clr = best_clr.max(hard.min_terrain_clearance_m);
                        let soft =
                            raycast_3d_view(view, [cx, cy], req.observer_h_agl, ap, ah, true);
                        if soft.clear {
                            foliage_vis += 1;
                        }
                    }
                }
                if hard_vis == 0 {
                    continue;
                }

                // Reverse-slope hull-down check 20m behind observer away from target.
                let ux = (cx - tx) / dist;
                let uy = (cy - ty) / dist;
                let back_z = view.elev_at(cx + ux * 20.0, cy + uy * 20.0);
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

        (tz, total_eval, picked)
    });

    if req.mark_in_eden && !picked.is_empty() && coordinator.is_eden_live() {
        let markers: Vec<_> = picked
            .iter()
            .enumerate()
            .map(|(i, p)| {
                json!({
                    "x": p.pos_xy_asl[0],
                    "y": p.pos_xy_asl[1],
                    "shape": "ICON",
                    "marker_type": "mil_triangle",
                    "color": "ColorWEST",
                    "text": format!("OW#{} ({:.0}m, {:+.0}m)", i + 1, p.range_m, p.elev_advantage_m),
                    "a": 0.85,
                    "b": 0.85,
                    "angle_deg": p.bearing_to_target_deg,
                    "alpha": 0.9
                })
            })
            .collect();
        let _ = coordinator.call_sqf(
            "draw_overlay",
            json!({
                "clear_existing": false,
                "markers": markers,
                "polylines": [],
                "comments": [],
                "notification": format!("AI Bridge: Marked {} overwatch positions", picked.len())
            }),
            Duration::from_secs(6),
        );
    }

    Ok(FindOverwatchResponse {
        target_xy_asl: [round2(tx), round2(ty), round2(tz)],
        candidates_evaluated: total_eval,
        positions: picked,
    })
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
fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}
