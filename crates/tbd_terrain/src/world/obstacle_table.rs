//! Cache-friendly Structure-of-Arrays (SoA) obstacle table and 64m spatial hash grid.
//!
//! Hot numeric attributes (`pos_x`, `pos_y`, `pos_z`, `radius_m`, `phys_radius_m`,
//! `height_m`, `category`) sit in parallel dense arrays so 3D raycasting and Meijster EDT
//! stamping never dereference cold heap-allocated `String` names.

use std::collections::{HashMap, HashSet};
use tbd_protocol::messages::terrain::{ObstacleCategory, StaticObstacle};

/// Spatial hash cell size in meters for 3D obstacle queries.
pub const OBSTACLE_CELL_M: f64 = 64.0;

/// Structure-of-Arrays (SoA) table of static and mission 3D obstacles indexed by 64m cells.
#[derive(Debug, Default, Clone)]
pub struct ObstacleTable {
    /// World X coordinate (meters East) per obstacle.
    pub pos_x: Vec<f64>,
    /// World Y coordinate (meters North) per obstacle.
    pub pos_y: Vec<f64>,
    /// Base world Z coordinate (meters ASL) per obstacle.
    pub pos_z: Vec<f64>,
    /// Visual/canopy horizontal radius (meters) per obstacle.
    pub radius_m: Vec<f64>,
    /// Physical trunk/footprint collision radius (meters) per obstacle.
    pub phys_radius_m: Vec<f64>,
    /// Total height above base (meters) per obstacle.
    pub height_m: Vec<f64>,
    /// Compass yaw angle (degrees) per obstacle.
    pub yaw_deg: Vec<f64>,
    /// Semantic category per obstacle.
    pub category: Vec<ObstacleCategory>,
    /// Enterable `buildingPos` count per obstacle.
    pub enterable_positions: Vec<u16>,
    ids: Vec<u64>,
    names: Vec<String>,
    dedup: HashSet<(i64, i64, u8)>,
    spatial_grid: HashMap<(i32, i32), Vec<u32>>,
}

impl ObstacleTable {
    /// Returns the number of unique obstacles stored in this table.
    pub fn len(&self) -> usize {
        self.pos_x.len()
    }

    /// Returns `true` when no obstacles are stored.
    pub fn is_empty(&self) -> bool {
        self.pos_x.is_empty()
    }

    /// Inserts an obstacle if its quantized `(x, y, category)` key is not already present.
    pub fn insert(&mut self, obs: StaticObstacle) {
        let key = (
            (obs.pos_xy_asl[0] * 5.0).round() as i64,
            (obs.pos_xy_asl[1] * 5.0).round() as i64,
            obs.category as u8,
        );
        if !self.dedup.insert(key) {
            return;
        }
        let gx = (obs.pos_xy_asl[0] / OBSTACLE_CELL_M).floor() as i32;
        let gy = (obs.pos_xy_asl[1] / OBSTACLE_CELL_M).floor() as i32;
        let idx = self.pos_x.len() as u32;

        self.pos_x.push(obs.pos_xy_asl[0]);
        self.pos_y.push(obs.pos_xy_asl[1]);
        self.pos_z.push(obs.pos_xy_asl[2]);
        self.radius_m.push(obs.radius_m);
        self.phys_radius_m.push(obs.phys_radius_m);
        self.height_m.push(obs.height_m);
        self.yaw_deg.push(obs.yaw_deg);
        self.category.push(obs.category);
        self.enterable_positions
            .push(obs.enterable_positions.min(u16::MAX as usize) as u16);
        self.ids.push(obs.id);
        self.names.push(obs.name);

        self.spatial_grid.entry((gx, gy)).or_default().push(idx);
    }

    /// Returns dense obstacle indices inside spatial hash cell `(gx, gy)` (`64m` grid).
    #[inline]
    pub fn cell_indices(&self, gx: i32, gy: i32) -> &[u32] {
        self.spatial_grid
            .get(&(gx, gy))
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    /// Returns the cold class/model name string for obstacle `idx`.
    #[inline]
    pub fn name(&self, idx: usize) -> &str {
        self.names.get(idx).map(String::as_str).unwrap_or("")
    }

    /// Materializes a [`StaticObstacle`] DTO copy for index `idx`.
    pub fn to_dto(&self, idx: usize) -> StaticObstacle {
        StaticObstacle {
            id: self.ids[idx],
            category: self.category[idx],
            name: self.names[idx].clone(),
            pos_xy_asl: [self.pos_x[idx], self.pos_y[idx], self.pos_z[idx]],
            radius_m: self.radius_m[idx],
            phys_radius_m: self.phys_radius_m[idx],
            height_m: self.height_m[idx],
            yaw_deg: self.yaw_deg[idx],
            enterable_positions: self.enterable_positions[idx] as usize,
        }
    }

    /// Queries all obstacles whose center or visual footprint intersects `radius_m` of `(cx, cy)`.
    pub fn query_radius(&self, cx: f64, cy: f64, radius_m: f64) -> Vec<StaticObstacle> {
        let pad = radius_m + 16.0;
        let gx0 = ((cx - pad) / OBSTACLE_CELL_M).floor() as i32;
        let gx1 = ((cx + pad) / OBSTACLE_CELL_M).floor() as i32;
        let gy0 = ((cy - pad) / OBSTACLE_CELL_M).floor() as i32;
        let gy1 = ((cy + pad) / OBSTACLE_CELL_M).floor() as i32;

        let mut out = Vec::new();
        for gy in gy0..=gy1 {
            for gx in gx0..=gx1 {
                for &raw_idx in self.cell_indices(gx, gy) {
                    let idx = raw_idx as usize;
                    let dx = self.pos_x[idx] - cx;
                    let dy = self.pos_y[idx] - cy;
                    let reach = radius_m + self.radius_m[idx];
                    if dx * dx + dy * dy <= reach * reach {
                        out.push(self.to_dto(idx));
                    }
                }
            }
        }
        out
    }
}
