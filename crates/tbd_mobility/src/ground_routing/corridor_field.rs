//! Structure-of-Arrays (SoA) corridor obstacle, road, water, and exposure distance field.

use crate::distance_field::meijster_edt_2d;
use tbd_protocol::messages::terrain::ObstacleCategory;
use tbd_terrain::TerrainWorld;

pub(crate) const FLAG_WATER: u8 = 0x01;
pub(crate) const FLAG_BRIDGE: u8 = 0x02;
pub(crate) const FLAG_CRUSH: u8 = 0x04;

pub(crate) const RCODE_NONE: u8 = 0;
pub(crate) const RCODE_TRACK: u8 = 1;
pub(crate) const RCODE_ROAD: u8 = 2;
pub(crate) const RCODE_MAIN: u8 = 3;

/// Dense SoA corridor field holding Meijster EDT distances, road codes, water/bridge flags, and exposure.
pub(crate) struct CorridorField {
    pub(crate) x0: f64,
    pub(crate) y0: f64,
    pub(crate) ob_step: f64,
    pub(crate) ob_nx: usize,
    pub(crate) ob_ny: usize,
    pub(crate) mob_step: f64,
    pub(crate) mob_nx: usize,
    pub(crate) mob_ny: usize,
    pub(crate) d_hard: Vec<f32>,
    pub(crate) d_tree: Vec<f32>,
    pub(crate) road_code: Vec<u8>,
    pub(crate) flags: Vec<u8>,
    pub(crate) exposure: Vec<f32>,
}

impl CorridorField {
    /// Rasterizes cliffs, water, SoA obstacles, and roads inside the corridor around `start_xy` -> `goal_xy`.
    pub(crate) fn build(world: &TerrainWorld, start_xy: [f64; 2], goal_xy: [f64; 2]) -> Self {
        let wsize = world.world_size_m();
        let span = (goal_xy[0] - start_xy[0])
            .abs()
            .max((goal_xy[1] - start_xy[1]).abs());
        let pad = (span * 0.35).clamp(450.0, 2200.0);

        let mut min_x = start_xy[0].min(goal_xy[0]) - pad;
        let mut min_y = start_xy[1].min(goal_xy[1]) - pad;
        let mut max_x = start_xy[0].max(goal_xy[0]) + pad;
        let mut max_y = start_xy[1].max(goal_xy[1]) + pad;
        if wsize > 0.0 {
            min_x = min_x.clamp(8.0, (wsize - 64.0).max(8.0));
            min_y = min_y.clamp(8.0, (wsize - 64.0).max(8.0));
            max_x = max_x.clamp(min_x + 48.0, wsize - 8.0);
            max_y = max_y.clamp(min_y + 48.0, wsize - 8.0);
        }

        let box_max = (max_x - min_x).max(max_y - min_y);
        let ob_step = if box_max <= 7500.0 {
            3.75
        } else if box_max <= 15_000.0 {
            5.0
        } else {
            10.0
        };
        let mob_step = ob_step * 2.0;

        let ob_nx = (((max_x - min_x) / ob_step).ceil() as usize + 1).max(8);
        let ob_ny = (((max_y - min_y) / ob_step).ceil() as usize + 1).max(8);
        let mob_nx = (((max_x - min_x) / mob_step).floor() as usize + 1).max(4);
        let mob_ny = (((max_y - min_y) / mob_step).floor() as usize + 1).max(4);
        let ob_total = ob_nx * ob_ny;

        let mut hard_mask = vec![false; ob_total];
        let mut tree_mask = vec![false; ob_total];
        let mut road_code = vec![RCODE_NONE; ob_total];
        let mut flags = vec![0_u8; ob_total];
        let mut exposure = vec![0.80_f32; ob_total];

        // 1. Stamp steep cliffs (> 34 deg) & water cells.
        for oy in 0..ob_ny {
            let wy = min_y + (oy as f64) * ob_step;
            let row = oy * ob_nx;
            for ox in 0..ob_nx {
                let wx = min_x + (ox as f64) * ob_step;
                let (_, slope_deg) = world.normal_and_slope(wx, wy);
                if slope_deg > 34.0 {
                    hard_mask[row + ox] = true;
                }
                let surf = world.surface_at(wx, wy);
                if surf.is_water || world.elev_at(wx, wy) < -0.25 {
                    flags[row + ox] |= FLAG_WATER;
                }
            }
        }

        // 2. Stamp 3D static & mission obstacles directly from SoA ObstacleTable.
        let obs = world.obstacles();
        let gx0 = ((min_x - 32.0) / 64.0).floor() as i32;
        let gx1 = ((max_x + 32.0) / 64.0).floor() as i32;
        let gy0 = ((min_y - 32.0) / 64.0).floor() as i32;
        let gy1 = ((max_y + 32.0) / 64.0).floor() as i32;

        for gy in gy0..=gy1 {
            for gx in gx0..=gx1 {
                for &raw_idx in obs.cell_indices(gx, gy) {
                    let idx = raw_idx as usize;
                    let ox_w = obs.pos_x[idx];
                    let oy_w = obs.pos_y[idx];
                    let r = obs.phys_radius_m[idx].max(0.0);
                    let ix0 = (((ox_w - r - min_x) / ob_step).floor() as isize).max(0) as usize;
                    let ix1 = (((ox_w + r - min_x) / ob_step).ceil() as isize)
                        .clamp(0, (ob_nx - 1) as isize) as usize;
                    let iy0 = (((oy_w - r - min_y) / ob_step).floor() as isize).max(0) as usize;
                    let iy1 = (((oy_w + r - min_y) / ob_step).ceil() as isize)
                        .clamp(0, (ob_ny - 1) as isize) as usize;

                    match obs.category[idx] {
                        ObstacleCategory::Pond => {
                            let r2 = r * r;
                            for cy in iy0..=iy1 {
                                let dy = (min_y + cy as f64 * ob_step) - oy_w;
                                for cx in ix0..=ix1 {
                                    let dx = (min_x + cx as f64 * ob_step) - ox_w;
                                    if dx * dx + dy * dy <= r2 {
                                        flags[cy * ob_nx + cx] |= FLAG_WATER;
                                    }
                                }
                            }
                        }
                        ObstacleCategory::Bush | ObstacleCategory::Crushable => {
                            let cx = ((ox_w - min_x) / ob_step).round() as isize;
                            let cy = ((oy_w - min_y) / ob_step).round() as isize;
                            if cx >= 0 && (cx as usize) < ob_nx && cy >= 0 && (cy as usize) < ob_ny
                            {
                                flags[cy as usize * ob_nx + cx as usize] |= FLAG_CRUSH;
                            }
                        }
                        ObstacleCategory::Tree => {
                            stamp_mask_with_halo(
                                &mut tree_mask,
                                &mut exposure,
                                ob_nx,
                                ob_ny,
                                min_x,
                                min_y,
                                ob_step,
                                ox_w,
                                oy_w,
                                r,
                                0.10,
                            );
                        }
                        ObstacleCategory::Building
                        | ObstacleCategory::Wall
                        | ObstacleCategory::Rock
                        | ObstacleCategory::Pole
                        | ObstacleCategory::MissionObject => {
                            stamp_mask_with_halo(
                                &mut hard_mask,
                                &mut exposure,
                                ob_nx,
                                ob_ny,
                                min_x,
                                min_y,
                                ob_step,
                                ox_w,
                                oy_w,
                                r,
                                0.16,
                            );
                        }
                        ObstacleCategory::Other => {}
                    }
                }
            }
        }

        // 3. Exact O(W*H) Meijster 2D EDT for hard & tree obstacle clearance fields.
        let mut d_hard = meijster_edt_2d(&hard_mask, ob_nx, ob_ny, ob_step as f32, 30.0);
        let mut d_tree = meijster_edt_2d(&tree_mask, ob_nx, ob_ny, ob_step as f32, 30.0);

        // 4. Stamp road segments and bridge water-clearing flags.
        for rd in world.roads().all() {
            let rx_min = rd.beg_xy_asl[0].min(rd.end_xy_asl[0]) - 12.0;
            let rx_max = rd.beg_xy_asl[0].max(rd.end_xy_asl[0]) + 12.0;
            let ry_min = rd.beg_xy_asl[1].min(rd.end_xy_asl[1]) - 12.0;
            let ry_max = rd.beg_xy_asl[1].max(rd.end_xy_asl[1]) + 12.0;
            if rx_max < min_x || rx_min > max_x || ry_max < min_y || ry_min > max_y {
                continue;
            }
            let hw = (rd.width_m * 0.5 + 1.0).clamp(2.8, 9.5);
            let rcode = classify_road_code(&rd.road_type);
            let ix0 = (((rx_min - min_x) / ob_step).floor() as isize).max(0) as usize;
            let ix1 = (((rx_max - min_x) / ob_step).ceil() as isize).clamp(0, (ob_nx - 1) as isize)
                as usize;
            let iy0 = (((ry_min - min_y) / ob_step).floor() as isize).max(0) as usize;
            let iy1 = (((ry_max - min_y) / ob_step).ceil() as isize).clamp(0, (ob_ny - 1) as isize)
                as usize;

            let vx = rd.end_xy_asl[0] - rd.beg_xy_asl[0];
            let vy = rd.end_xy_asl[1] - rd.beg_xy_asl[1];
            let l2 = vx * vx + vy * vy;

            for cy in iy0..=iy1 {
                let py = min_y + (cy as f64) * ob_step;
                let row = cy * ob_nx;
                for cx in ix0..=ix1 {
                    let px = min_x + (cx as f64) * ob_step;
                    let t = if l2 < 1e-4 {
                        0.0
                    } else {
                        (((px - rd.beg_xy_asl[0]) * vx + (py - rd.beg_xy_asl[1]) * vy) / l2)
                            .clamp(0.0, 1.0)
                    };
                    let d =
                        (px - (rd.beg_xy_asl[0] + t * vx)).hypot(py - (rd.beg_xy_asl[1] + t * vy));
                    if d <= hw {
                        if rcode > road_code[row + cx] {
                            road_code[row + cx] = rcode;
                        }
                        if rd.is_bridge {
                            flags[row + cx] |= FLAG_BRIDGE;
                            flags[row + cx] &= !FLAG_WATER;
                            d_hard[row + cx] = d_hard[row + cx].max(4.0);
                        }
                        d_tree[row + cx] = d_tree[row + cx].max(3.2);
                        d_hard[row + cx] = d_hard[row + cx].max(2.6);
                    }
                }
            }
        }

        Self {
            x0: min_x,
            y0: min_y,
            ob_step,
            ob_nx,
            ob_ny,
            mob_step,
            mob_nx,
            mob_ny,
            d_hard,
            d_tree,
            road_code,
            flags,
            exposure,
        }
    }

    #[inline]
    pub(crate) fn sample(&self, x: f64, y: f64) -> (f64, f64, u8, u8, f64) {
        let ox = ((x - self.x0) / self.ob_step).round() as isize;
        let oy = ((y - self.y0) / self.ob_step).round() as isize;
        if ox < 0 || oy < 0 || (ox as usize) >= self.ob_nx || (oy as usize) >= self.ob_ny {
            return (0.0, 0.0, RCODE_NONE, 0, 1.0);
        }
        let idx = (oy as usize) * self.ob_nx + (ox as usize);
        (
            self.d_hard[idx] as f64,
            self.d_tree[idx] as f64,
            self.road_code[idx],
            self.flags[idx],
            self.exposure[idx] as f64,
        )
    }

    #[inline]
    pub(crate) fn mob_xy(&self, node: usize) -> (f64, f64) {
        let ix = node % self.mob_nx;
        let iy = node / self.mob_nx;
        (
            self.x0 + (ix as f64) * self.mob_step,
            self.y0 + (iy as f64) * self.mob_step,
        )
    }
}

#[allow(clippy::too_many_arguments)]
fn stamp_mask_with_halo(
    mask: &mut [bool],
    exposure: &mut [f32],
    nx: usize,
    ny: usize,
    x0: f64,
    y0: f64,
    step: f64,
    ox_w: f64,
    oy_w: f64,
    r: f64,
    conceal_drop: f32,
) {
    let cx_c = (((ox_w - x0) / step).round() as isize).clamp(0, (nx - 1) as isize) as usize;
    let cy_c = (((oy_w - y0) / step).round() as isize).clamp(0, (ny - 1) as isize) as usize;
    mask[cy_c * nx + cx_c] = true;

    if r > step * 0.6 {
        let ix0 = (((ox_w - r - x0) / step).floor() as isize).max(0) as usize;
        let ix1 = (((ox_w + r - x0) / step).ceil() as isize).clamp(0, (nx - 1) as isize) as usize;
        let iy0 = (((oy_w - r - y0) / step).floor() as isize).max(0) as usize;
        let iy1 = (((oy_w + r - y0) / step).ceil() as isize).clamp(0, (ny - 1) as isize) as usize;
        let r2 = r * r;
        for cy in iy0..=iy1 {
            let dy = (y0 + cy as f64 * step) - oy_w;
            for cx in ix0..=ix1 {
                let dx = (x0 + cx as f64 * step) - ox_w;
                if dx * dx + dy * dy <= r2 {
                    mask[cy * nx + cx] = true;
                }
            }
        }
    }

    let rad_cells = ((10.0 / step).ceil() as isize).max(1);
    for dy in -rad_cells..=rad_cells {
        let ny_i = cy_c as isize + dy;
        if ny_i < 0 || (ny_i as usize) >= ny {
            continue;
        }
        for dx in -rad_cells..=rad_cells {
            let nx_i = cx_c as isize + dx;
            if nx_i < 0 || (nx_i as usize) >= nx {
                continue;
            }
            let idx = (ny_i as usize) * nx + (nx_i as usize);
            exposure[idx] = (exposure[idx] - conceal_drop).max(0.12);
        }
    }
}

fn classify_road_code(road_type: &str) -> u8 {
    let up = road_type.to_ascii_uppercase();
    if up.contains("MAIN") || up.contains("RUNWAY") {
        RCODE_MAIN
    } else if up == "ROAD" {
        RCODE_ROAD
    } else {
        RCODE_TRACK
    }
}
