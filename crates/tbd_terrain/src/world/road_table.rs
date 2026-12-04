//! Deduplicated road segment table and 128m spatial hash index.

use std::collections::{HashMap, HashSet};
use tbd_protocol::messages::terrain::RoadSegment;

/// Spatial hash cell size in meters for road segment queries.
pub const ROAD_CELL_M: f64 = 128.0;

/// Deduplicated table of road and bridge segments indexed on a 128m spatial grid.
#[derive(Debug, Default, Clone)]
pub struct RoadTable {
    segments: Vec<RoadSegment>,
    dedup: HashSet<(i64, i64, i64, i64)>,
    spatial_grid: HashMap<(i32, i32), Vec<u32>>,
}

impl RoadTable {
    /// Inserts a road segment if neither it nor its reversed orientation is already indexed.
    pub fn insert(&mut self, rd: RoadSegment) {
        let key = (
            (rd.beg_xy_asl[0] * 2.0).round() as i64,
            (rd.beg_xy_asl[1] * 2.0).round() as i64,
            (rd.end_xy_asl[0] * 2.0).round() as i64,
            (rd.end_xy_asl[1] * 2.0).round() as i64,
        );
        let rev_key = (key.2, key.3, key.0, key.1);
        if self.dedup.contains(&key) || self.dedup.contains(&rev_key) {
            return;
        }
        self.dedup.insert(key);

        let min_gx = (rd.beg_xy_asl[0].min(rd.end_xy_asl[0]) / ROAD_CELL_M).floor() as i32;
        let max_gx = (rd.beg_xy_asl[0].max(rd.end_xy_asl[0]) / ROAD_CELL_M).floor() as i32;
        let min_gy = (rd.beg_xy_asl[1].min(rd.end_xy_asl[1]) / ROAD_CELL_M).floor() as i32;
        let max_gy = (rd.beg_xy_asl[1].max(rd.end_xy_asl[1]) / ROAD_CELL_M).floor() as i32;
        let idx = self.segments.len() as u32;
        self.segments.push(rd);

        for gy in min_gy..=max_gy {
            for gx in min_gx..=max_gx {
                self.spatial_grid.entry((gx, gy)).or_default().push(idx);
            }
        }
    }

    /// Returns all indexed road segments.
    #[inline]
    pub fn all(&self) -> &[RoadSegment] {
        &self.segments
    }

    /// Queries all road segments whose bounding box intersects `[min_x, max_x] x [min_y, max_y]`.
    pub fn query_bbox(&self, min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> Vec<RoadSegment> {
        let gx0 = ((min_x - 20.0) / ROAD_CELL_M).floor() as i32;
        let gx1 = ((max_x + 20.0) / ROAD_CELL_M).floor() as i32;
        let gy0 = ((min_y - 20.0) / ROAD_CELL_M).floor() as i32;
        let gy1 = ((max_y + 20.0) / ROAD_CELL_M).floor() as i32;

        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for gy in gy0..=gy1 {
            for gx in gx0..=gx1 {
                if let Some(indices) = self.spatial_grid.get(&(gx, gy)) {
                    for &raw_idx in indices {
                        if seen.insert(raw_idx) {
                            let r = &self.segments[raw_idx as usize];
                            let rx0 = r.beg_xy_asl[0].min(r.end_xy_asl[0]);
                            let rx1 = r.beg_xy_asl[0].max(r.end_xy_asl[0]);
                            let ry0 = r.beg_xy_asl[1].min(r.end_xy_asl[1]);
                            let ry1 = r.beg_xy_asl[1].max(r.end_xy_asl[1]);
                            if rx1 >= min_x && rx0 <= max_x && ry1 >= min_y && ry0 <= max_y {
                                out.push(r.clone());
                            }
                        }
                    }
                }
            }
        }
        out
    }
}
