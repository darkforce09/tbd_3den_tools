//! Anisotropic Any-Angle Lazy Theta* graph search over [`CorridorField`].

use crate::ground_routing::corridor_field::CorridorField;
use crate::ground_routing::edge_cost_evaluator::{eval_point_speed, segment_travel_cost};
use crate::kinematics::DerivedDynamics;
use std::cmp::Ordering;
use std::collections::BinaryHeap;
use tbd_protocol::messages::mobility::RouteMode;
use tbd_terrain::TerrainWorld;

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

/// Runs Anisotropic Any-Angle Lazy Theta* over `field` and returns the ordered waypoint node chain.
pub(crate) fn search_lazy_theta_star(
    world: &TerrainWorld,
    field: &CorridorField,
    dyn_p: &DerivedDynamics,
    mode: RouteMode,
    threat_origins: &[[f64; 2]],
    start_xy: [f64; 2],
    goal_xy: [f64; 2],
) -> Option<Vec<usize>> {
    let src = find_nearest_passable_node(world, field, dyn_p, mode, start_xy)?;
    let dst = find_nearest_passable_node(world, field, dyn_p, mode, goal_xy)?;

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

        let pu = parent[u];
        if pu != u && pu != usize::MAX {
            let (px_w, py_w) = field.mob_xy(pu);
            let seg_d = (ux_w - px_w).hypot(uy_w - py_w);
            let ray_c = if seg_d <= 155.0 {
                segment_travel_cost(
                    world,
                    field,
                    dyn_p,
                    mode,
                    threat_origins,
                    [px_w, py_w],
                    [ux_w, uy_w],
                )
            } else {
                None
            };

            if let Some(rcost) = ray_c {
                let turn_pen = turn_penalty_s(field, dyn_p, parent[pu], pu, u);
                g_cost[u] = g_cost[pu] + (rcost + turn_pen) as f32;
            } else {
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
                        world,
                        field,
                        dyn_p,
                        mode,
                        threat_origins,
                        [nbx, nby],
                        [ux_w, uy_w],
                    ) {
                        let cand = g_cost[nb]
                            + (ec + turn_penalty_s(field, dyn_p, parent[nb], nb, u)) as f32;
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
                if let Some(front) = heap.peek()
                    && best_g + h_u > front.f_cost + 0.35
                {
                    state[u] = 1;
                    heap.push(HeapEntry {
                        f_cost: best_g + h_u,
                        node: u,
                    });
                    continue;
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
                world,
                field,
                dyn_p,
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
                    world,
                    field,
                    dyn_p,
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
    Some(chain)
}

fn find_nearest_passable_node(
    world: &TerrainWorld,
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
                if eval_point_speed(world, field, dyn_p, mode, &[], px, py, 1.0, 0.0, true)
                    .is_some()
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
