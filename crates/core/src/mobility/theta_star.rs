//! Corridor-windowed Meijster 2D EDT + Anisotropic Any-Angle Lazy Theta* continuous
//! pathfinder + 22-iteration obstacle-repulsive elastic smoothing.

use crate::mobility::edt::meijster_edt_2d;
use crate::mobility::kinematics::{
    eval_infantry_speed_ms, format_mmss, integrate_longitudinal_profile,
    steady_directional_speed_ms, DerivedDynamics, RouteStation,
};
use crate::terrain::{TerrainReadView, WorldTerrainStore};
use std::cmp::Ordering;
use std::collections::BinaryHeap;
use tbd_protocol::subsystems::mobility::{RouteMode, SolveRouteResponse, VehiclePhysicsSpec};
use tbd_protocol::subsystems::terrain::{ObstacleCategory, SurfaceClassPhysics};

const FLAG_WATER: u8 = 0x01;
const FLAG_BRIDGE: u8 = 0x02;
const FLAG_CRUSH: u8 = 0x04;

const RCODE_NONE: u8 = 0;
const RCODE_TRACK: u8 = 1;
const RCODE_ROAD: u8 = 2;
const RCODE_MAIN: u8 = 3;

#[derive(Copy, Clone, PartialEq)]
struct HeapEntry {
    f_cost: f32,
    node: usize,
}

impl Eq for HeapEntry {}

impl Ord for HeapEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .f_cost
            .partial_cmp(&self.f_cost)
            .unwrap_or(Ordering::Equal)
    }
}

impl PartialOrd for HeapEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

struct CorridorField {
    x0: f64,
    y0: f64,
    ob_step: f64,
    ob_nx: usize,
    ob_ny: usize,
    mob_step: f64,
    mob_nx: usize,
    mob_ny: usize,
    d_hard: Vec<f32>,
    d_tree: Vec<f32>,
    road_code: Vec<u8>,
    flags: Vec<u8>,
    exposure: Vec<f32>,
}

impl CorridorField {
    fn build(view: &TerrainReadView<'_>, start_xy: [f64; 2], goal_xy: [f64; 2]) -> Self {
        let wsize = view.world_size_m();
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

        // Adapt grid step smoothly so both 1 km tactical routes (3.75m EDT / 7.5m Theta*)
        // and 20 km cross-map marches stay sub-second and bounded in RAM.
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
                let (_, slope_deg) = view.normal_and_slope(wx, wy);
                if slope_deg > 34.0 {
                    hard_mask[row + ox] = true;
                }
                let surf = view.surface_at(wx, wy);
                if surf.is_water || view.elev_at(wx, wy) < -0.25 {
                    flags[row + ox] |= FLAG_WATER;
                }
            }
        }

        // 2. Stamp 3D static & mission obstacles into binary masks for exact O(N) Meijster 2D EDT.
        let gx0 = ((min_x - 32.0) / 64.0).floor() as i32;
        let gx1 = ((max_x + 32.0) / 64.0).floor() as i32;
        let gy0 = ((min_y - 32.0) / 64.0).floor() as i32;
        let gy1 = ((max_y + 32.0) / 64.0).floor() as i32;

        for gy in gy0..=gy1 {
            for gx in gx0..=gx1 {
                for o in view.cell_obstacles(gx, gy) {
                    let ox_w = o.pos_xy_asl[0];
                    let oy_w = o.pos_xy_asl[1];
                    let r = o.phys_radius_m.max(0.0);
                    let ix0 = (((ox_w - r - min_x) / ob_step).floor() as isize).max(0) as usize;
                    let ix1 = (((ox_w + r - min_x) / ob_step).ceil() as isize)
                        .clamp(0, (ob_nx - 1) as isize) as usize;
                    let iy0 = (((oy_w - r - min_y) / ob_step).floor() as isize).max(0) as usize;
                    let iy1 = (((oy_w + r - min_y) / ob_step).ceil() as isize)
                        .clamp(0, (ob_ny - 1) as isize) as usize;

                    match o.category {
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
                            tree_mask_stamp(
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
                            tree_mask_stamp(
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

        // 3. Run exact O(W*H) Meijster 2D Euclidean Distance Transforms for hard & tree masks!
        let mut d_hard = meijster_edt_2d(&hard_mask, ob_nx, ob_ny, ob_step as f32, 30.0);
        let mut d_tree = meijster_edt_2d(&tree_mask, ob_nx, ob_ny, ob_step as f32, 30.0);

        // 4. Stamp road segments with exact road half-width & bridge water-clearing flags.
        for rd in view.all_roads() {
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
    fn sample(&self, x: f64, y: f64) -> (f64, f64, u8, u8, f64) {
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
    fn mob_xy(&self, node: usize) -> (f64, f64) {
        let ix = node % self.mob_nx;
        let iy = node / self.mob_nx;
        (
            self.x0 + (ix as f64) * self.mob_step,
            self.y0 + (iy as f64) * self.mob_step,
        )
    }
}

#[allow(clippy::too_many_arguments)]
fn tree_mask_stamp(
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

    // Concealment halo within ~10m reduces open-ground exposure score for tactical routing.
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

/// Solves a ground vehicle or dismounted infantry trajectory using Meijster 2D EDT +
/// Any-Angle Lazy Theta* + 22-iteration obstacle-repulsive smoothing + kinematic integration.
#[allow(clippy::too_many_arguments)]
pub fn solve_ground_or_infantry(
    store: &WorldTerrainStore,
    spec: &VehiclePhysicsSpec,
    start_xy: [f64; 2],
    goal_xy: [f64; 2],
    mode: RouteMode,
    threat_origins: &[[f64; 2]],
    infantry_gear_kg: f64,
    cold_start_s: f64,
) -> SolveRouteResponse {
    let is_soldier = spec.simulation.eq_ignore_ascii_case("soldier");
    if is_soldier {
        return solve_infantry_route(store, spec, start_xy, goal_xy, infantry_gear_kg, false);
    }

    let dyn_p = DerivedDynamics::from_spec(spec);

    let solved_xy_and_stations = store.with_reader(|view| {
        let field = CorridorField::build(view, start_xy, goal_xy);
        let src = find_nearest_passable_node(view, &field, &dyn_p, mode, start_xy)?;
        let dst = find_nearest_passable_node(view, &field, &dyn_p, mode, goal_xy)?;

        let n_nodes = field.mob_nx * field.mob_ny;
        let mut g_cost = vec![f32::INFINITY; n_nodes];
        let mut parent = vec![usize::MAX; n_nodes];
        let mut state = vec![0_u8; n_nodes];
        let mut heap = BinaryHeap::new();

        let (gx_w, gy_w) = field.mob_xy(dst);
        let (sx_w, sy_w) = field.mob_xy(src);
        let v_heur = dyn_p.max_speed_ms.max(2.0);

        g_cost[src] = 0.0;
        parent[src] = src;
        state[src] = 1;
        heap.push(HeapEntry {
            f_cost: (((gx_w - sx_w).hypot(gy_w - sy_w)) / v_heur) as f32,
            node: src,
        });

        let nbr8: [(isize, isize); 8] = [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ];

        while let Some(HeapEntry { node: u, .. }) = heap.pop() {
            if state[u] == 2 {
                continue;
            }
            let ux_i = u % field.mob_nx;
            let uy_i = u / field.mob_nx;
            let (ux_w, uy_w) = field.mob_xy(u);

            // Lazy Theta* line-of-sight chord validation on pop!
            let pu = parent[u];
            if pu != u && pu != usize::MAX {
                let (px_w, py_w) = field.mob_xy(pu);
                let seg_d = (ux_w - px_w).hypot(uy_w - py_w);
                let ray_c = if seg_d <= 155.0 {
                    segment_travel_cost(
                        view,
                        &field,
                        &dyn_p,
                        mode,
                        threat_origins,
                        [px_w, py_w],
                        [ux_w, uy_w],
                    )
                } else {
                    None
                };

                if let Some(rcost) = ray_c {
                    let turn_pen = turn_penalty_s(&field, &dyn_p, parent[pu], pu, u);
                    g_cost[u] = g_cost[pu] + (rcost + turn_pen) as f32;
                } else {
                    // Fallback to best closed 8-neighbor when chord hits an obstacle or cliff.
                    let mut best_g = f32::INFINITY;
                    let mut best_nb = usize::MAX;
                    for &(dx, dy) in &nbr8 {
                        let nxi = ux_i as isize + dx;
                        let nyi = uy_i as isize + dy;
                        if nxi < 0
                            || nyi < 0
                            || (nxi as usize) >= field.mob_nx
                            || (nyi as usize) >= field.mob_ny
                        {
                            continue;
                        }
                        let nb = (nyi as usize) * field.mob_nx + (nxi as usize);
                        if state[nb] != 2 {
                            continue;
                        }
                        let (nbx, nby) = field.mob_xy(nb);
                        if let Some(ec) = segment_travel_cost(
                            view,
                            &field,
                            &dyn_p,
                            mode,
                            threat_origins,
                            [nbx, nby],
                            [ux_w, uy_w],
                        ) {
                            let cand = g_cost[nb]
                                + (ec + turn_penalty_s(&field, &dyn_p, parent[nb], nb, u)) as f32;
                            if cand < best_g {
                                best_g = cand;
                                best_nb = nb;
                            }
                        }
                    }
                    if best_nb == usize::MAX {
                        state[u] = 0;
                        g_cost[u] = f32::INFINITY;
                        continue;
                    }
                    parent[u] = best_nb;
                    g_cost[u] = best_g;
                    let h_u = (((gx_w - ux_w).hypot(gy_w - uy_w)) / v_heur) as f32;
                    if let Some(front) = heap.peek() {
                        if best_g + h_u > front.f_cost + 0.35 {
                            state[u] = 1;
                            heap.push(HeapEntry {
                                f_cost: best_g + h_u,
                                node: u,
                            });
                            continue;
                        }
                    }
                }
            }

            state[u] = 2;
            if u == dst {
                break;
            }

            let par_u = parent[u];
            let (par_x, par_y) = field.mob_xy(par_u);

            for &(dx, dy) in &nbr8 {
                let vxi = ux_i as isize + dx;
                let vyi = uy_i as isize + dy;
                if vxi < 0
                    || vyi < 0
                    || (vxi as usize) >= field.mob_nx
                    || (vyi as usize) >= field.mob_ny
                {
                    continue;
                }
                let v = (vyi as usize) * field.mob_nx + (vxi as usize);
                if state[v] == 2 {
                    continue;
                }
                let (vx_w, vy_w) = field.mob_xy(v);
                let dux = vx_w - ux_w;
                let duy = vy_w - uy_w;
                let dl = dux.hypot(duy);
                let Some((v_loc, mult_loc, _, _, _)) = eval_point_speed(
                    view,
                    &field,
                    &dyn_p,
                    mode,
                    threat_origins,
                    vx_w,
                    vy_w,
                    dux / dl,
                    duy / dl,
                    false,
                ) else {
                    continue;
                };

                let dp = (vx_w - par_x).hypot(vy_w - par_y);
                let (cand_par, cand_g) = if par_u != u && dp <= 150.0 {
                    if let Some((v_mid, mult_mid, _, _, _)) = eval_point_speed(
                        view,
                        &field,
                        &dyn_p,
                        mode,
                        threat_origins,
                        0.5 * (par_x + vx_w),
                        0.5 * (par_y + vy_w),
                        (vx_w - par_x) / dp,
                        (vy_w - par_y) / dp,
                        false,
                    ) {
                        let v_eff = 0.5 * (v_loc + v_mid);
                        (par_u, g_cost[par_u] + ((dp / v_eff) * mult_mid) as f32)
                    } else {
                        (u, g_cost[u] + ((dl / v_loc) * mult_loc) as f32)
                    }
                } else {
                    (u, g_cost[u] + ((dl / v_loc) * mult_loc) as f32)
                };

                if cand_g < g_cost[v] {
                    g_cost[v] = cand_g;
                    parent[v] = cand_par;
                    state[v] = 1;
                    let h = (((gx_w - vx_w).hypot(gy_w - vy_w)) / v_heur) as f32;
                    heap.push(HeapEntry {
                        f_cost: cand_g + h,
                        node: v,
                    });
                }
            }
        }

        if state[dst] != 2 {
            return None;
        }

        // Reconstruct any-angle waypoint chain and resample to ~12m stations for elastic smoothing.
        let mut chain = Vec::new();
        let mut cur = dst;
        while cur != usize::MAX && chain.len() < 8192 {
            chain.push(cur);
            if cur == src || parent[cur] == cur {
                break;
            }
            cur = parent[cur];
        }
        chain.reverse();

        let mut dense: Vec<[f64; 2]> = vec![start_xy];
        for (idx, &nid) in chain.iter().enumerate() {
            let (wx, wy) = if idx + 1 == chain.len() {
                (goal_xy[0], goal_xy[1])
            } else {
                field.mob_xy(nid)
            };
            let prev = *dense.last().unwrap();
            let seg = (wx - prev[0]).hypot(wy - prev[1]);
            if seg < 1.5 {
                continue;
            }
            let nsub = ((seg / 12.0).ceil() as usize).max(1);
            for s in 1..=nsub {
                let f = (s as f64) / (nsub as f64);
                dense.push([prev[0] + f * (wx - prev[0]), prev[1] + f * (wy - prev[1])]);
                if dense.len() >= 4096 {
                    break;
                }
            }
        }

        // 22 iterations of obstacle-safe elastic curvature smoothing + EDT repulsive push!
        for _ in 0..22 {
            if dense.len() < 3 {
                break;
            }
            for i in 1..dense.len() - 1 {
                let tx = 0.5 * (dense[i - 1][0] + dense[i + 1][0]);
                let ty = 0.5 * (dense[i - 1][1] + dense[i + 1][1]);
                let mut nx = dense[i][0] + 0.28 * (tx - dense[i][0]);
                let mut ny = dense[i][1] + 0.28 * (ty - dense[i][1]);

                let (dh, dt, rc, _, _) = field.sample(nx, ny);
                let clr = (dh - dyn_p.veh_radius_m).min(dt - dyn_p.veh_radius_m);
                if (rc == RCODE_NONE || mode == RouteMode::Offroad) && clr < 3.0 {
                    let st = field.ob_step;
                    let (dhr, dtr, _, _, _) = field.sample(nx + st, ny);
                    let (dhl, dtl, _, _, _) = field.sample(nx - st, ny);
                    let (dhu, dtu, _, _, _) = field.sample(nx, ny + st);
                    let (dhd, dtd, _, _, _) = field.sample(nx, ny - st);
                    let gx = dhr.min(dtr) - dhl.min(dtl);
                    let gy = dhu.min(dtu) - dhd.min(dtd);
                    let gl = gx.hypot(gy);
                    if gl > 1e-3 {
                        nx += 0.60 * (gx / gl);
                        ny += 0.60 * (gy / gl);
                    }
                }

                let dir_x = dense[i + 1][0] - dense[i - 1][0];
                let dir_y = dense[i + 1][1] - dense[i - 1][1];
                let dl = dir_x.hypot(dir_y);
                if dl > 0.5 {
                    if let Some((v_ok, _, marg, _, _)) = eval_point_speed(
                        view,
                        &field,
                        &dyn_p,
                        mode,
                        threat_origins,
                        nx,
                        ny,
                        dir_x / dl,
                        dir_y / dl,
                        true,
                    ) {
                        if v_ok > 0.2 && marg >= 0.28 {
                            dense[i] = [nx, ny];
                        }
                    }
                }
            }
        }

        // Build stations for coupled kinematic integration.
        let mut stations = Vec::with_capacity(dense.len());
        for i in 0..dense.len() {
            let (ux, uy) = if i + 1 < dense.len() {
                let dx = dense[i + 1][0] - dense[i][0];
                let dy = dense[i + 1][1] - dense[i][1];
                let dl = dx.hypot(dy).max(1e-3);
                (dx / dl, dy / dl)
            } else if i > 0 {
                let dx = dense[i][0] - dense[i - 1][0];
                let dy = dense[i][1] - dense[i - 1][1];
                let dl = dx.hypot(dy).max(1e-3);
                (dx / dl, dy / dl)
            } else {
                (1.0, 0.0)
            };

            let z = view.elev_at(dense[i][0], dense[i][1]);
            let (v_cap, _, marg, surf, rcat) = eval_point_speed(
                view,
                &field,
                &dyn_p,
                mode,
                threat_origins,
                dense[i][0],
                dense[i][1],
                ux,
                uy,
                true,
            )
            .unwrap_or((
                1.8,
                1.0,
                2.0,
                SurfaceClassPhysics {
                    name: "default".into(),
                    rough: 0.08,
                    max_speed_coef: 0.9,
                    mu_lat: 0.74,
                    is_water: false,
                },
                0,
            ));

            stations.push(RouteStation {
                x: dense[i][0],
                y: dense[i][1],
                z,
                v_cap_ms: v_cap.max(1.5),
                rough: surf.rough,
                mu_lat: surf.mu_lat,
                road_cat: rcat,
                clearance_m: marg,
            });
        }

        Some(stations)
    });

    let Some(stations) = solved_xy_and_stations else {
        return unreachable_response(spec, mode);
    };

    let prof = integrate_longitudinal_profile(&dyn_p, &stations, cold_start_s, 0.0);
    let dismount_s = if spec.cargo_seats == 0 {
        0.0
    } else if spec.cargo_seats <= 6 {
        3.5
    } else {
        5.5
    };
    let boots_s = prof.vehicle_halt_s + dismount_s;
    let landmarks = store.describe_route_landmarks(&prof.decimated_points);

    SolveRouteResponse {
        reachable: true,
        spec: spec.clone(),
        mode,
        distance_m: prof.distance_m,
        distance_km: ((prof.distance_m / 1000.0) * 100.0).round() / 100.0,
        paved_pct: prof.paved_pct,
        track_pct: prof.track_pct,
        offroad_pct: prof.offroad_pct,
        min_obs_clearance_m: prof.min_clearance_m,
        vehicle_halt_s: prof.vehicle_halt_s,
        lead_boots_s: ((boots_s * 10.0).round()) / 10.0,
        lead_boots_mmss: format_mmss(boots_s),
        time_saved_vs_road_s: None,
        avg_speed_kmh: prof.avg_speed_kmh,
        peak_speed_kmh: prof.peak_speed_kmh,
        dismount_rp_xy: None,
        via_landmarks: landmarks,
        phase_ticks: prof.phase_ticks,
        points: prof.decimated_points,
        helicopter: None,
    }
}

/// Solves a dismounted infantry route over terrain, slopes, and forest cover.
pub fn solve_infantry_route(
    store: &WorldTerrainStore,
    spec: &VehiclePhysicsSpec,
    start_xy: [f64; 2],
    goal_xy: [f64; 2],
    gear_kg: f64,
    assault_dash: bool,
) -> SolveRouteResponse {
    let d2d = (goal_xy[0] - start_xy[0]).hypot(goal_xy[1] - start_xy[1]);
    let steps = ((d2d / 16.0).ceil() as usize).max(2);

    let (tot_3d, tot_t, peak_v, ticks, pts) = store.with_reader(|view| {
        let mut tot_3d = 0.0_f64;
        let mut tot_t = 0.0_f64;
        let mut peak_v = 0.0_f64;
        let mut next_min = 60.0_f64;
        let mut ticks = Vec::new();
        let mut pts = vec![[round1(start_xy[0]), round1(start_xy[1])]];

        let mut px = start_xy[0];
        let mut py = start_xy[1];
        let mut pz = view.elev_at(px, py);

        for k in 1..=steps {
            let f = (k as f64) / (steps as f64);
            let qx = start_xy[0] + f * (goal_xy[0] - start_xy[0]);
            let qy = start_xy[1] + f * (goal_xy[1] - start_xy[1]);
            let qz = view.elev_at(qx, qy);
            let ds2 = (qx - px).hypot(qy - py);
            let dz = qz - pz;
            let ds3 = ds2.hypot(dz).max(0.2);
            let sin_t = (dz / ds3).clamp(-0.95, 0.95);
            let surf = view.surface_at(qx, qy);
            let is_forest = surf.rough >= 0.11;
            let vm = if surf.is_water {
                1.35
            } else {
                eval_infantry_speed_ms(gear_kg, sin_t, is_forest, assault_dash)
            };
            peak_v = peak_v.max(vm);
            let dt = ds3 / vm;
            while tot_t + dt >= next_min {
                let frac = ((next_min - tot_t) / dt.max(1e-6)).clamp(0.0, 1.0);
                ticks.push(tbd_protocol::subsystems::mobility::PhaseTick {
                    time_s: next_min as u32,
                    label: format_mmss(next_min),
                    xy: [round1(px + frac * (qx - px)), round1(py + frac * (qy - py))],
                    speed_kmh: round1(vm * 3.6),
                });
                next_min += 60.0;
            }
            tot_t += dt;
            tot_3d += ds3;
            px = qx;
            py = qy;
            pz = qz;
            if k == steps || k % 4 == 0 {
                pts.push([round1(qx), round1(qy)]);
            }
        }
        (tot_3d, tot_t, peak_v, ticks, pts)
    });

    let landmarks = store.describe_route_landmarks(&pts);
    SolveRouteResponse {
        reachable: true,
        spec: spec.clone(),
        mode: RouteMode::Terrain,
        distance_m: round1(tot_3d),
        distance_km: ((tot_3d / 1000.0) * 100.0).round() / 100.0,
        paved_pct: 0.0,
        track_pct: 0.0,
        offroad_pct: 100.0,
        min_obs_clearance_m: 2.0,
        vehicle_halt_s: round1(tot_t),
        lead_boots_s: round1(tot_t),
        lead_boots_mmss: format_mmss(tot_t),
        time_saved_vs_road_s: None,
        avg_speed_kmh: round1((tot_3d / tot_t.max(0.5)) * 3.6),
        peak_speed_kmh: round1(peak_v * 3.6),
        dismount_rp_xy: None,
        via_landmarks: landmarks,
        phase_ticks: ticks,
        points: pts,
        helicopter: None,
    }
}

pub(crate) fn unreachable_response(
    spec: &VehiclePhysicsSpec,
    mode: RouteMode,
) -> SolveRouteResponse {
    SolveRouteResponse {
        reachable: false,
        spec: spec.clone(),
        mode,
        distance_m: 0.0,
        distance_km: 0.0,
        paved_pct: 0.0,
        track_pct: 0.0,
        offroad_pct: 0.0,
        min_obs_clearance_m: 0.0,
        vehicle_halt_s: 0.0,
        lead_boots_s: 0.0,
        lead_boots_mmss: "T+00:00".to_string(),
        time_saved_vs_road_s: None,
        avg_speed_kmh: 0.0,
        peak_speed_kmh: 0.0,
        dismount_rp_xy: None,
        via_landmarks: Vec::new(),
        phase_ticks: Vec::new(),
        points: Vec::new(),
        helicopter: None,
    }
}

fn find_nearest_passable_node(
    view: &TerrainReadView<'_>,
    field: &CorridorField,
    dyn_p: &DerivedDynamics,
    mode: RouteMode,
    xy: [f64; 2],
) -> Option<usize> {
    let cx = (((xy[0] - field.x0) / field.mob_step).round() as isize)
        .clamp(0, (field.mob_nx - 1) as isize);
    let cy = (((xy[1] - field.y0) / field.mob_step).round() as isize)
        .clamp(0, (field.mob_ny - 1) as isize);

    for rad in 0..=18_isize {
        let mut best: Option<(usize, f64)> = None;
        for dy in -rad..=rad {
            let gy = cy + dy;
            if gy < 0 || (gy as usize) >= field.mob_ny {
                continue;
            }
            for dx in -rad..=rad {
                if dx.abs() != rad && dy.abs() != rad {
                    continue;
                }
                let gx = cx + dx;
                if gx < 0 || (gx as usize) >= field.mob_nx {
                    continue;
                }
                let nid = (gy as usize) * field.mob_nx + (gx as usize);
                let (px, py) = field.mob_xy(nid);
                if eval_point_speed(view, field, dyn_p, mode, &[], px, py, 1.0, 0.0, true).is_some()
                {
                    let d2 = (px - xy[0]).powi(2) + (py - xy[1]).powi(2);
                    if best.is_none_or(|(_, bd2)| d2 < bd2) {
                        best = Some((nid, d2));
                    }
                }
            }
        }
        if let Some((nid, _)) = best {
            return Some(nid);
        }
    }
    None
}

fn turn_penalty_s(
    field: &CorridorField,
    dyn_p: &DerivedDynamics,
    p2: usize,
    p1: usize,
    u: usize,
) -> f64 {
    if p2 == usize::MAX || p2 == p1 || p1 == u {
        return 0.0;
    }
    let (x0, y0) = field.mob_xy(p2);
    let (x1, y1) = field.mob_xy(p1);
    let (x2, y2) = field.mob_xy(u);
    let ax = x1 - x0;
    let ay = y1 - y0;
    let bx = x2 - x1;
    let by = y2 - y1;
    let la = ax.hypot(ay);
    let lb = bx.hypot(by);
    if la < 1.0 || lb < 1.0 {
        return 0.0;
    }
    let dot = ((ax * bx + ay * by) / (la * lb)).clamp(-1.0, 1.0);
    if dot > 0.985 {
        return 0.0;
    }
    let v_typ = dyn_p.max_speed_ms * 0.52;
    (v_typ / (2.2 * dyn_p.a_brake_paved)) * (1.0 - dot)
}

fn segment_travel_cost(
    view: &TerrainReadView<'_>,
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
            view,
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
        let z_f = view.elev_at(sx + 3.0 * ux, sy + 3.0 * uy);
        let z_b = view.elev_at(sx - 3.0 * ux, sy - 3.0 * uy);
        let dz_ds = (z_f - z_b) / 6.0;
        let cos_th = (1.0 / (1.0 + dz_ds * dz_ds)).max(0.04).sqrt();
        let ds_3d = step_2d / cos_th;
        total += (ds_3d / v) * mult;
    }

    Some(total)
}

#[allow(clippy::too_many_arguments)]
fn eval_point_speed(
    view: &TerrainReadView<'_>,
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
            let ex = exact_cylinder_clearance(view, dyn_p, x, y);
            if ex <= 0.0 {
                return None;
            }
            margin = margin.min(ex);
        }
    } else {
        margin = margin.max(0.8);
    }

    let chord = 6.0;
    let z_c = view.elev_at(x, y);
    let z_f = view.elev_at(x + chord * ux, y + chord * uy);
    let z_b = view.elev_at(x - chord * ux, y - chord * uy);
    let z_r = view.elev_at(x + chord * uy, y - chord * ux);
    let z_l = view.elev_at(x - chord * uy, y + chord * ux);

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
        (view.surface_at(x, y), 0_u8)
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

fn exact_cylinder_clearance(
    view: &TerrainReadView<'_>,
    dyn_p: &DerivedDynamics,
    x: f64,
    y: f64,
) -> f64 {
    let cx = (x / 64.0).floor() as i32;
    let cy = (y / 64.0).floor() as i32;
    let mut min_margin = 25.0_f64;
    for dy in -1..=1 {
        for dx in -1..=1 {
            for o in view.cell_obstacles(cx + dx, cy + dy) {
                let req = match o.category {
                    ObstacleCategory::Building
                    | ObstacleCategory::Wall
                    | ObstacleCategory::Rock
                    | ObstacleCategory::Pole
                    | ObstacleCategory::MissionObject => o.phys_radius_m + dyn_p.veh_radius_m,
                    ObstacleCategory::Tree => o.phys_radius_m + dyn_p.tree_radius_req_m,
                    ObstacleCategory::Bush | ObstacleCategory::Crushable
                        if !dyn_p.can_crush_light =>
                    {
                        0.65 + dyn_p.veh_radius_m * 0.5
                    }
                    _ => continue,
                };
                let d = (x - o.pos_xy_asl[0]).hypot(y - o.pos_xy_asl[1]);
                min_margin = min_margin.min(d - req);
            }
        }
    }
    min_margin
}

#[inline]
fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}
