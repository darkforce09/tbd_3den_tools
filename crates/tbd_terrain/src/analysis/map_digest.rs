//! Pure whole-map topological summary (`terrain.map_digest`) extracting settlements,
//! airfields, prominent peaks, primary road corridors, and bridge chokepoints.

use crate::world::TerrainWorld;
use tbd_protocol::messages::terrain::{
    ChokepointSummary, MapDigestRequest, MapDigestResponse, ProminentPeak, RoadCorridorSummary,
    WorldLocation,
};

/// Builds a compact whole-map topological summary purely from `world`.
pub fn build_map_digest(world: &TerrainWorld, req: &MapDigestRequest) -> MapDigestResponse {
    let cap = req.max_items_per_category.clamp(5, 100);
    let world_name = world.world_name().to_string();
    let world_size_m = world.world_size_m();
    let locations = world.locations();
    let airfields = world.airports().to_vec();
    let roads = world.roads().all();

    let eff_size = if world_size_m > 0.0 {
        world_size_m
    } else {
        10_240.0
    };

    let grid_n = 64_usize;
    let step = eff_size / ((grid_n - 1) as f64);
    let mut min_elev = f64::INFINITY;
    let mut max_elev = f64::NEG_INFINITY;
    let mut water_cells = 0_usize;
    let mut z_grid = vec![0.0_f64; grid_n * grid_n];

    for iy in 0..grid_n {
        let y = (iy as f64) * step;
        for ix in 0..grid_n {
            let x = (ix as f64) * step;
            let z = world.elev_at(x, y);
            z_grid[iy * grid_n + ix] = z;
            min_elev = min_elev.min(z);
            max_elev = max_elev.max(z);
            if z < 0.0 || world.surface_at(x, y).is_water {
                water_cells += 1;
            }
        }
    }

    if !min_elev.is_finite() {
        min_elev = 0.0;
        max_elev = 0.0;
    }

    let mut settlements: Vec<WorldLocation> = locations
        .iter()
        .filter(|l| {
            !l.name.is_empty()
                && !matches!(
                    l.kind.as_str(),
                    "Hill" | "Mount" | "NameMarine" | "ViewPoint"
                )
        })
        .cloned()
        .collect();
    settlements.sort_by_key(|l| match l.kind.as_str() {
        "NameCityCapital" => 0,
        "Airport" | "Strategic" => 1,
        "NameCity" => 2,
        "NameVillage" => 3,
        _ => 4,
    });
    settlements.truncate(cap);

    let mut peak_cands: Vec<ProminentPeak> = locations
        .iter()
        .filter(|l| matches!(l.kind.as_str(), "Hill" | "Mount"))
        .map(|l| ProminentPeak {
            name: if l.name.is_empty() {
                format!("Hill {:.0}m", l.pos_xy_asl[2])
            } else {
                l.name.clone()
            },
            pos_xy_asl: [
                round1(l.pos_xy_asl[0]),
                round1(l.pos_xy_asl[1]),
                round1(world.elev_at(l.pos_xy_asl[0], l.pos_xy_asl[1])),
            ],
        })
        .collect();

    for iy in 2..grid_n - 2 {
        for ix in 2..grid_n - 2 {
            let z = z_grid[iy * grid_n + ix];
            if z < 20.0 {
                continue;
            }
            let mut is_local_max = true;
            for dy in -2_isize..=2 {
                for dx in -2_isize..=2 {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let nz = z_grid
                        [((iy as isize + dy) as usize) * grid_n + (ix as isize + dx) as usize];
                    if nz > z {
                        is_local_max = false;
                        break;
                    }
                }
                if !is_local_max {
                    break;
                }
            }
            if is_local_max {
                let px = (ix as f64) * step;
                let py = (iy as f64) * step;
                peak_cands.push(ProminentPeak {
                    name: format!("Peak {:.0}m ({})", z, world.nearest_landmark_label(px, py)),
                    pos_xy_asl: [round1(px), round1(py), round1(z)],
                });
            }
        }
    }

    peak_cands.sort_by(|a, b| {
        b.pos_xy_asl[2]
            .partial_cmp(&a.pos_xy_asl[2])
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut prominent_peaks: Vec<ProminentPeak> = Vec::new();
    for p in peak_cands {
        if prominent_peaks.iter().all(|ep| {
            (ep.pos_xy_asl[0] - p.pos_xy_asl[0]).hypot(ep.pos_xy_asl[1] - p.pos_xy_asl[1]) >= 850.0
        }) {
            prominent_peaks.push(p);
            if prominent_peaks.len() >= cap {
                break;
            }
        }
    }

    let mut chokepoints: Vec<ChokepointSummary> = Vec::new();
    for rd in roads {
        if rd.is_bridge {
            let mx = 0.5 * (rd.beg_xy_asl[0] + rd.end_xy_asl[0]);
            let my = 0.5 * (rd.beg_xy_asl[1] + rd.end_xy_asl[1]);
            let mz = 0.5 * (rd.beg_xy_asl[2] + rd.end_xy_asl[2]);
            if chokepoints
                .iter()
                .all(|c| (c.pos_xy_asl[0] - mx).hypot(c.pos_xy_asl[1] - my) >= 120.0)
            {
                chokepoints.push(ChokepointSummary {
                    kind: "bridge".to_string(),
                    pos_xy_asl: [round1(mx), round1(my), round1(mz)],
                    description: format!("{} ({:.1}m wide)", rd.road_type, rd.width_m),
                    near_location: world.nearest_landmark_label(mx, my),
                });
                if chokepoints.len() >= cap {
                    break;
                }
            }
        }
    }

    let mut corridors = Vec::new();
    for rtype in ["MAIN ROAD", "ROAD"] {
        let matching: Vec<_> = roads
            .iter()
            .filter(|r| r.road_type.eq_ignore_ascii_case(rtype))
            .collect();
        if matching.is_empty() {
            continue;
        }
        let total_m: f64 = matching
            .iter()
            .map(|r| (r.end_xy_asl[0] - r.beg_xy_asl[0]).hypot(r.end_xy_asl[1] - r.beg_xy_asl[1]))
            .sum();
        let stride = (matching.len() / 6).max(1);
        let samples: Vec<[f64; 2]> = matching
            .iter()
            .step_by(stride)
            .take(6)
            .map(|r| [round1(r.beg_xy_asl[0]), round1(r.beg_xy_asl[1])])
            .collect();
        corridors.push(RoadCorridorSummary {
            label: format!("{rtype} Network"),
            road_type: rtype.to_string(),
            span_km: ((total_m / 1000.0) * 100.0).round() / 100.0,
            sample_xy: samples,
        });
    }

    MapDigestResponse {
        world_name,
        world_size_m: eff_size,
        min_elev_asl_m: ((min_elev * 100.0).round()) / 100.0,
        max_elev_asl_m: ((max_elev * 100.0).round()) / 100.0,
        water_fraction: ((water_cells as f64 / (grid_n * grid_n) as f64) * 1000.0).round() / 1000.0,
        major_settlements: settlements,
        airfields,
        prominent_peaks,
        major_road_corridors: corridors,
        bridges_and_chokepoints: chokepoints,
    }
}

#[inline]
fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}
