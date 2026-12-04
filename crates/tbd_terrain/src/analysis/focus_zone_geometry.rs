//! Pure 2D AI Focus Zone geometry builder, point-in-zone tests, and offline terrain inspection.

use crate::world::TerrainWorld;
use std::collections::BTreeMap;
use tbd_protocol::messages::editor::{FocusZone, FocusZoneShape, InspectZoneResponse};
use tbd_protocol::messages::terrain::{BuildingFootprint, ObstacleCategory};

/// Builds a [`FocusZone`] from explicit polygon vertices or center/dimensions, falling back to `default_center_xy`.
#[allow(clippy::too_many_arguments)]
pub fn build_focus_zone(
    world: &TerrainWorld,
    label: &str,
    center_xy: Option<[f64; 2]>,
    default_center_xy: [f64; 2],
    width_m: Option<f64>,
    height_m: Option<f64>,
    angle_deg: f64,
    polygon_xy: &[[f64; 2]],
) -> FocusZone {
    if polygon_xy.len() >= 3 {
        let min_x = polygon_xy
            .iter()
            .map(|p| p[0])
            .fold(f64::INFINITY, f64::min);
        let max_x = polygon_xy
            .iter()
            .map(|p| p[0])
            .fold(f64::NEG_INFINITY, f64::max);
        let min_y = polygon_xy
            .iter()
            .map(|p| p[1])
            .fold(f64::INFINITY, f64::min);
        let max_y = polygon_xy
            .iter()
            .map(|p| p[1])
            .fold(f64::NEG_INFINITY, f64::max);
        let cx = 0.5 * (min_x + max_x);
        let cy = 0.5 * (min_y + max_y);
        return FocusZone {
            label: label.to_string(),
            source: "rpc".to_string(),
            shape: FocusZoneShape::Polygon,
            center_xy_asl: [cx, cy, world.elev_at(cx, cy)],
            width_m: (max_x - min_x).max(10.0),
            height_m: (max_y - min_y).max(10.0),
            angle_deg: 0.0,
            polygon_xy: polygon_xy.to_vec(),
        };
    }

    let [cx, cy] = center_xy.unwrap_or(default_center_xy);
    FocusZone {
        label: label.to_string(),
        source: "rpc".to_string(),
        shape: FocusZoneShape::Rectangle,
        center_xy_asl: [cx, cy, world.elev_at(cx, cy)],
        width_m: width_m.unwrap_or(400.0).max(10.0),
        height_m: height_m.unwrap_or(400.0).max(10.0),
        angle_deg,
        polygon_xy: Vec::new(),
    }
}

/// Returns `true` when world point `(x, y)` lies inside `zone`.
pub fn point_in_zone(zone: &FocusZone, x: f64, y: f64) -> bool {
    match zone.shape {
        FocusZoneShape::Polygon if zone.polygon_xy.len() >= 3 => {
            point_in_polygon(x, y, &zone.polygon_xy)
        }
        FocusZoneShape::Ellipse => {
            let (lx, ly) = to_local_rotated(zone, x, y);
            let a = (zone.width_m * 0.5).max(1.0);
            let b = (zone.height_m * 0.5).max(1.0);
            (lx / a).powi(2) + (ly / b).powi(2) <= 1.0
        }
        _ => {
            let (lx, ly) = to_local_rotated(zone, x, y);
            lx.abs() <= zone.width_m * 0.5 && ly.abs() <= zone.height_m * 0.5
        }
    }
}

/// Evaluates elevation, slope, surface breakdown, cover, buildings, and roads inside `zone` purely from `world`.
pub fn inspect_zone_offline(
    world: &TerrainWorld,
    zone: FocusZone,
    grid_steps: usize,
) -> InspectZoneResponse {
    let steps = grid_steps.clamp(5, 41);
    let cx = zone.center_xy_asl[0];
    let cy = zone.center_xy_asl[1];
    let hw = (zone.width_m * 0.5).max(5.0);
    let hh = (zone.height_m * 0.5).max(5.0);

    let mut min_z = f64::INFINITY;
    let mut max_z = f64::NEG_INFINITY;
    let mut sum_sl = 0.0_f64;
    let mut max_sl = 0.0_f64;
    let mut n_samples = 0_usize;
    let mut surf_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut elev_rows = Vec::with_capacity(steps);

    for iy in 0..steps {
        let sy = (cy - hh) + (iy as f64 / ((steps - 1) as f64)) * (2.0 * hh);
        let mut row = Vec::with_capacity(steps);
        for ix in 0..steps {
            let sx = (cx - hw) + (ix as f64 / ((steps - 1) as f64)) * (2.0 * hw);
            let z = world.elev_at(sx, sy);
            row.push(((z * 100.0).round()) / 100.0);
            if point_in_zone(&zone, sx, sy) {
                min_z = min_z.min(z);
                max_z = max_z.max(z);
                let (_, sl) = world.normal_and_slope(sx, sy);
                sum_sl += sl;
                max_sl = max_sl.max(sl);
                n_samples += 1;
                let sname = world.surface_at(sx, sy).name;
                *surf_counts.entry(sname).or_insert(0) += 1;
            }
        }
        elev_rows.push(row);
    }

    if !min_z.is_finite() {
        min_z = 0.0;
        max_z = 0.0;
    }
    let mut surf_pct = BTreeMap::new();
    let denom = n_samples.max(1) as f64;
    for (k, cnt) in surf_counts {
        surf_pct.insert(k, (((cnt as f64 / denom) * 1000.0).round()) / 10.0);
    }

    let rad = hw.hypot(hh);
    let obs = world.query_obstacles(cx, cy, rad);
    let mut trees = 0_usize;
    let mut walls = 0_usize;
    let mut total_bpos = 0_usize;
    let mut buildings = Vec::new();
    for o in obs {
        if !point_in_zone(&zone, o.pos_xy_asl[0], o.pos_xy_asl[1]) {
            continue;
        }
        match o.category {
            ObstacleCategory::Tree => trees += 1,
            ObstacleCategory::Wall | ObstacleCategory::Rock => walls += 1,
            ObstacleCategory::Building => {
                total_bpos += o.enterable_positions;
                if buildings.len() < 200 {
                    buildings.push(BuildingFootprint {
                        class_name: o.name.clone(),
                        model: String::new(),
                        pos_xy_asl: o.pos_xy_asl,
                        dir_deg: o.yaw_deg,
                        dims_xyz_m: [o.radius_m * 2.0, o.radius_m * 2.0, o.height_m],
                        enterable_positions: o.enterable_positions,
                    });
                }
            }
            _ => {}
        }
    }

    let roads = world.query_roads_bbox(cx - hw, cy - hh, cx + hw, cy + hh);

    InspectZoneResponse {
        zone,
        min_elev_asl_m: ((min_z * 100.0).round()) / 100.0,
        max_elev_asl_m: ((max_z * 100.0).round()) / 100.0,
        relief_m: (((max_z - min_z) * 100.0).round()) / 100.0,
        mean_slope_deg: (((sum_sl / denom) * 10.0).round()) / 10.0,
        max_slope_deg: ((max_sl * 10.0).round()) / 10.0,
        surface_breakdown_pct: surf_pct,
        tree_count: trees,
        wall_rock_count: walls,
        total_building_positions: total_bpos,
        elevation_grid_rows: elev_rows,
        buildings,
        roads,
        mission_objects: Vec::new(),
        mission_groups: Vec::new(),
        mission_markers: Vec::new(),
    }
}

fn to_local_rotated(zone: &FocusZone, x: f64, y: f64) -> (f64, f64) {
    let dx = x - zone.center_xy_asl[0];
    let dy = y - zone.center_xy_asl[1];
    let rad = zone.angle_deg.to_radians();
    let ca = rad.cos();
    let sa = rad.sin();
    (dx * ca - dy * sa, dx * sa + dy * ca)
}

fn point_in_polygon(x: f64, y: f64, poly: &[[f64; 2]]) -> bool {
    let mut inside = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let (xi, yi) = (poly[i][0], poly[i][1]);
        let (xj, yj) = (poly[j][0], poly[j][1]);
        let intersect =
            ((yi > y) != (yj > y)) && (x < (xj - xi) * (y - yi) / (yj - yi + 1e-12) + xi);
        if intersect {
            inside = !inside;
        }
        j = i;
    }
    inside
}
