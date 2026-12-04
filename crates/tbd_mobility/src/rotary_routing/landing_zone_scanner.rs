//! Rotor-clear `fast_lz`, LOS-masked `masked_lz`, and ground `dismount_rp` scanners.

use tbd_protocol::messages::mobility::{FindLzsResponse, LandingZoneCandidate};
use tbd_protocol::messages::terrain::ObstacleCategory;
use tbd_terrain::{TerrainWorld, raycast_3d};

/// Finds rotor-clear `fast_lz`, LOS-masked `masked_lz`, and ground `dismount_rp` purely on `world`.
pub fn find_landing_zones(
    world: &TerrainWorld,
    target_xy: [f64; 2],
    friendly_origin_xy: Option<[f64; 2]>,
    required_clear_radius_m: f64,
    threat_origins: &[[f64; 2]],
) -> FindLzsResponse {
    let req_r = required_clear_radius_m.max(15.0);
    let fast_lz = scan_fast_lz(world, target_xy, friendly_origin_xy, req_r, threat_origins);
    let masked_lz = scan_masked_lz(
        world,
        target_xy,
        friendly_origin_xy,
        req_r + 1.0,
        threat_origins,
        &fast_lz,
    );
    let rp_xy = find_dismount_rp(world, target_xy, friendly_origin_xy, (170.0, 340.0));
    let rp_z = world.elev_at(rp_xy[0], rp_xy[1]);

    FindLzsResponse {
        fast_lz,
        masked_lz,
        dismount_rp_xy_asl: [round1(rp_xy[0]), round1(rp_xy[1]), round1(rp_z)],
    }
}

/// Finds an approach-side concealed/defilade ground dismount rally point off `target_xy`.
pub fn find_dismount_rp(
    world: &TerrainWorld,
    target_xy: [f64; 2],
    friendly_origin_xy: Option<[f64; 2]>,
    standoff_r: (f64, f64),
) -> [f64; 2] {
    let tx = target_xy[0];
    let ty = target_xy[1];
    let tz = world.elev_at(tx, ty);
    let wsize = world.world_size_m();
    let (ux, uy) = friendly_unit_vec(target_xy, friendly_origin_xy);

    let mut best_xy = [tx + ux * 220.0, ty + uy * 220.0];
    let mut best_score = f64::NEG_INFINITY;

    let step = 30.0;
    let r_max = standoff_r.1;
    let n = ((2.0 * r_max) / step).ceil() as isize;
    for iy in -n..=n {
        for ix in -n..=n {
            let cx = tx + (ix as f64) * step * 0.5;
            let cy = ty + (iy as f64) * step * 0.5;
            if wsize > 0.0 && (cx < 20.0 || cy < 20.0 || cx > wsize - 20.0 || cy > wsize - 20.0) {
                continue;
            }
            let d = (cx - tx).hypot(cy - ty);
            if d < standoff_r.0 || d > standoff_r.1 {
                continue;
            }
            if world.surface_at(cx, cy).is_water {
                continue;
            }
            let (_, sl) = world.normal_and_slope(cx, cy);
            if sl > 20.0 {
                continue;
            }
            let align = ((cx - tx) * ux + (cy - ty) * uy) / d;
            if align < -0.15 {
                continue;
            }
            let (clear_r, tree_cover) = point_clearance_and_cover(world, cx, cy);
            if clear_r < 4.5 {
                continue;
            }
            let cz = world.elev_at(cx, cy);
            let defilade = if cz < tz - 2.0 { 14.0 } else { 0.0 };
            let conceal = (tree_cover.min(10) as f64) * 2.2;
            let sc = align * 26.0 + defilade + conceal - (d - 230.0).abs() * 0.08;
            if sc > best_score {
                best_score = sc;
                best_xy = [round1(cx), round1(cy)];
            }
        }
    }

    best_xy
}

pub(crate) fn scan_fast_lz(
    world: &TerrainWorld,
    target_xy: [f64; 2],
    friendly_origin_xy: Option<[f64; 2]>,
    req_r: f64,
    threats: &[[f64; 2]],
) -> LandingZoneCandidate {
    let tx = target_xy[0];
    let ty = target_xy[1];
    if let Some((sl, clr)) = check_rotor_clear(world, tx, ty, req_r) {
        let exp = count_threat_los(world, [tx, ty], threats);
        return LandingZoneCandidate {
            pos_xy_asl: [round1(tx), round1(ty), round1(world.elev_at(tx, ty))],
            standoff_m: 0.0,
            slope_deg: round1(sl),
            clear_radius_m: round1(clr),
            exposed_to_threats: exp,
        };
    }

    let (ux, uy) = friendly_unit_vec(target_xy, friendly_origin_xy);
    for r_step in 1..=24_usize {
        let r = (r_step as f64) * 20.0;
        let n_ang = ((2.0 * std::f64::consts::PI * r) / 24.0).ceil() as usize;
        let mut best: Option<(f64, LandingZoneCandidate)> = None;
        for k in 0..n_ang.max(12) {
            let ang = 2.0 * std::f64::consts::PI * (k as f64) / (n_ang.max(12) as f64);
            let cx = tx + r * ang.cos();
            let cy = ty + r * ang.sin();
            if let Some((sl, clr)) = check_rotor_clear(world, cx, cy, req_r) {
                let align = ((cx - tx) * ux + (cy - ty) * uy) / r;
                if best.as_ref().is_none_or(|(b, _)| align > *b) {
                    let exp = count_threat_los(world, [cx, cy], threats);
                    best = Some((
                        align,
                        LandingZoneCandidate {
                            pos_xy_asl: [round1(cx), round1(cy), round1(world.elev_at(cx, cy))],
                            standoff_m: round1(r),
                            slope_deg: round1(sl),
                            clear_radius_m: round1(clr),
                            exposed_to_threats: exp,
                        },
                    ));
                }
            }
        }
        if let Some((_, cand)) = best {
            return cand;
        }
    }

    let fx = tx + ux * 180.0;
    let fy = ty + uy * 180.0;
    LandingZoneCandidate {
        pos_xy_asl: [round1(fx), round1(fy), round1(world.elev_at(fx, fy))],
        standoff_m: 180.0,
        slope_deg: round1(world.normal_and_slope(fx, fy).1),
        clear_radius_m: req_r,
        exposed_to_threats: count_threat_los(world, [fx, fy], threats),
    }
}

pub(crate) fn scan_masked_lz(
    world: &TerrainWorld,
    target_xy: [f64; 2],
    friendly_origin_xy: Option<[f64; 2]>,
    req_r: f64,
    threats: &[[f64; 2]],
    fallback: &LandingZoneCandidate,
) -> LandingZoneCandidate {
    let tx = target_xy[0];
    let ty = target_xy[1];
    let (ux, uy) = friendly_unit_vec(target_xy, friendly_origin_xy);
    let mut best_score = f64::NEG_INFINITY;
    let mut best = fallback.clone();

    let mut r = 260.0;
    while r <= 740.0 {
        let n_ang = (((2.0 * std::f64::consts::PI * r) / 36.0).ceil() as usize).max(16);
        for k in 0..n_ang {
            let ang = 2.0 * std::f64::consts::PI * (k as f64) / (n_ang as f64);
            let cx = tx + r * ang.cos();
            let cy = ty + r * ang.sin();
            if let Some((sl, clr)) = check_rotor_clear(world, cx, cy, req_r) {
                let exp = count_threat_los(world, [cx, cy], threats);
                let align = ((cx - tx) * ux + (cy - ty) * uy) / r;
                let sc = -(exp as f64) * 55.0 + align * 18.0 - r * 0.035;
                if sc > best_score {
                    best_score = sc;
                    best = LandingZoneCandidate {
                        pos_xy_asl: [round1(cx), round1(cy), round1(world.elev_at(cx, cy))],
                        standoff_m: round1(r),
                        slope_deg: round1(sl),
                        clear_radius_m: round1(clr),
                        exposed_to_threats: exp,
                    };
                }
            }
        }
        r += 35.0;
    }

    best
}

fn check_rotor_clear(world: &TerrainWorld, x: f64, y: f64, req_r: f64) -> Option<(f64, f64)> {
    let wsize = world.world_size_m();
    if wsize > 0.0 && (x < 35.0 || y < 35.0 || x > wsize - 35.0 || y > wsize - 35.0) {
        return None;
    }
    if world.surface_at(x, y).is_water {
        return None;
    }
    let (_, sl) = world.normal_and_slope(x, y);
    if sl > 12.0 {
        return None;
    }
    let (clr, _) = point_clearance_and_cover(world, x, y);
    if clr < req_r {
        return None;
    }
    Some((sl, clr.min(60.0)))
}

fn point_clearance_and_cover(world: &TerrainWorld, x: f64, y: f64) -> (f64, usize) {
    let obs = world.obstacles();
    let gx = (x / 64.0).floor() as i32;
    let gy = (y / 64.0).floor() as i32;
    let mut min_clr = 60.0_f64;
    let mut cover_cnt = 0_usize;
    for dy in -1..=1 {
        for dx in -1..=1 {
            for &raw_idx in obs.cell_indices(gx + dx, gy + dy) {
                let idx = raw_idx as usize;
                if matches!(
                    obs.category[idx],
                    ObstacleCategory::Building
                        | ObstacleCategory::Wall
                        | ObstacleCategory::Rock
                        | ObstacleCategory::Tree
                        | ObstacleCategory::Pole
                        | ObstacleCategory::MissionObject
                ) {
                    let d = (obs.pos_x[idx] - x).hypot(obs.pos_y[idx] - y);
                    min_clr = min_clr.min((d - obs.radius_m[idx]).max(0.0));
                    if d <= 30.0 {
                        cover_cnt += 1;
                    }
                }
            }
        }
    }
    (min_clr, cover_cnt)
}

fn count_threat_los(world: &TerrainWorld, lz_xy: [f64; 2], threats: &[[f64; 2]]) -> usize {
    let mut count = 0_usize;
    for &[thx, thy] in threats {
        let d = (lz_xy[0] - thx).hypot(lz_xy[1] - thy);
        if (150.0..=4500.0).contains(&d) {
            let los = raycast_3d(world, [thx, thy], 4.5, lz_xy, 8.0, true);
            if los.clear {
                count += 1;
            }
        }
    }
    count
}

fn friendly_unit_vec(target_xy: [f64; 2], friendly_origin_xy: Option<[f64; 2]>) -> (f64, f64) {
    if let Some([fx, fy]) = friendly_origin_xy {
        let dx = fx - target_xy[0];
        let dy = fy - target_xy[1];
        let n = dx.hypot(dy).max(1.0);
        (dx / n, dy / n)
    } else {
        (-1.0, 0.0)
    }
}

#[inline]
pub(crate) fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}
