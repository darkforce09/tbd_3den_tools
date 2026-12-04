//! Passive in-memory [`TerrainWorld`] holding heightfields, `512m x 512m` tiles,
//! SoA [`ObstacleTable`], [`RoadTable`], locations, and airfields.
//!
//! Contains zero SQLite handles, locks, or RPC callbacks; I/O systems apply updates
//! via [`TerrainWorld::apply_world_init`], [`TerrainWorld::ingest_tiles`], and
//! [`TerrainWorld::apply_wrp_import`].

use crate::formats::ImportedWrpData;
use crate::world::obstacle_table::ObstacleTable;
use crate::world::road_table::RoadTable;
use crate::world::surface_sampling::{
    default_meadow_surface, default_surfaces, split_quad, water_surface,
};
use std::collections::HashMap;
use tbd_protocol::messages::terrain::{
    AirportInfo, ImportWrpResponse, RoadSegment, StaticObstacle, SurfaceClassPhysics,
    TerrainTileData, WorldInitPayload, WorldInitResponse, WorldLocation,
};

/// Side length in world meters of each demand-streamed terrain/obstacle/road tile.
pub const TILE_SIZE_M: f64 = 512.0;

/// Dense uniform elevation heightmap imported from a `.wrp` / `.pbo` file.
#[derive(Debug, Clone)]
pub struct DenseElevation {
    /// Vertex count per axis (`grid_dim x grid_dim`).
    pub grid_dim: usize,
    /// Spacing in meters between adjacent heightmap vertices.
    pub cell_m: f64,
    /// Row-major (`iy * grid_dim + ix`) elevation array in meters ASL.
    pub elev: Vec<f32>,
}

/// Passive map-agnostic spatial world state queried by LOS, viewshed, overwatch,
/// mobility, and focus-zone engines.
#[derive(Debug, Clone)]
pub struct TerrainWorld {
    world_name: String,
    world_size_m: f64,
    native_grid_dim: usize,
    native_cell_m: f64,
    coarse_grid_dim: usize,
    coarse_elev_cm: Vec<i32>,
    locations: Vec<WorldLocation>,
    surfaces: Vec<SurfaceClassPhysics>,
    airports: Vec<AirportInfo>,
    dense: Option<DenseElevation>,
    tiles: HashMap<(i32, i32), TerrainTileData>,
    obstacles: ObstacleTable,
    roads: RoadTable,
}

impl Default for TerrainWorld {
    fn default() -> Self {
        Self {
            world_name: String::new(),
            world_size_m: 0.0,
            native_grid_dim: 0,
            native_cell_m: 4.0,
            coarse_grid_dim: 0,
            coarse_elev_cm: Vec::new(),
            locations: Vec::new(),
            surfaces: default_surfaces(),
            airports: Vec::new(),
            dense: None,
            tiles: HashMap::new(),
            obstacles: ObstacleTable::default(),
            roads: RoadTable::default(),
        }
    }
}

impl TerrainWorld {
    /// Returns `true` when no world metadata has been loaded yet.
    pub fn is_uninitialized(&self) -> bool {
        self.world_name.is_empty() || self.world_size_m <= 0.0
    }

    /// Active `worldName` string.
    pub fn world_name(&self) -> &str {
        &self.world_name
    }

    /// Square world extent in meters.
    pub fn world_size_m(&self) -> f64 {
        self.world_size_m
    }

    /// Returns `(world_name, world_size_m, cached_tile_count)`.
    pub fn summary(&self) -> (String, f64, usize) {
        (self.world_name.clone(), self.world_size_m, self.tiles.len())
    }

    /// Read-only access to the SoA [`ObstacleTable`].
    #[inline]
    pub fn obstacles(&self) -> &ObstacleTable {
        &self.obstacles
    }

    /// Read-only access to the indexed [`RoadTable`].
    #[inline]
    pub fn roads(&self) -> &RoadTable {
        &self.roads
    }

    /// Named settlements, hills, and landmarks from `CfgWorlds`.
    #[inline]
    pub fn locations(&self) -> &[WorldLocation] {
        &self.locations
    }

    /// Primary and secondary airfields from `CfgWorlds`.
    #[inline]
    pub fn airports(&self) -> &[AirportInfo] {
        &self.airports
    }

    /// Applies `payload` plus any `restored_tiles` loaded from `tbd_storage` into this world.
    pub fn apply_world_init(
        &mut self,
        payload: WorldInitPayload,
        restored_tiles: Vec<TerrainTileData>,
    ) -> WorldInitResponse {
        let mut next = Self {
            world_name: payload.world_name.clone(),
            world_size_m: payload.world_size_m.max(512.0),
            native_grid_dim: payload.native_grid_dim,
            native_cell_m: if payload.native_cell_m > 0.25 {
                payload.native_cell_m
            } else {
                4.0
            },
            coarse_grid_dim: payload.coarse_grid_dim,
            coarse_elev_cm: payload.coarse_elev_cm,
            locations: payload.locations,
            surfaces: if payload.surfaces.is_empty() {
                default_surfaces()
            } else {
                payload.surfaces
            },
            airports: payload.airports,
            ..Self::default()
        };

        for rd in payload.arterial_roads {
            next.roads.insert(rd);
        }
        for tile in restored_tiles {
            next.insert_tile(tile);
        }

        let restored = next.tiles.len();
        let location_count = next.locations.len();
        let world_name = next.world_name.clone();
        *self = next;

        WorldInitResponse {
            world_name,
            restored_tiles: restored,
            location_count,
        }
    }

    /// Ingests a batch of `512m x 512m` tiles into memory and returns total cached tile count.
    pub fn ingest_tiles(&mut self, world_name: &str, tiles: Vec<TerrainTileData>) -> usize {
        if self.world_name.is_empty() && !world_name.is_empty() {
            self.world_name = world_name.to_string();
            self.world_size_m = 16_384.0;
        }
        for tile in tiles {
            self.insert_tile(tile);
        }
        self.tiles.len()
    }

    /// Applies bulk-decoded `.wrp`/`.pbo` elevation, obstacles, and roads into memory.
    pub fn apply_wrp_import(
        &mut self,
        world_name: &str,
        imported: ImportedWrpData,
        cached_init: Option<WorldInitPayload>,
    ) -> ImportWrpResponse {
        if self.world_name != world_name {
            *self = Self::default();
            self.world_name = world_name.to_string();
            if let Some(init) = cached_init {
                self.locations = init.locations;
                if !init.surfaces.is_empty() {
                    self.surfaces = init.surfaces;
                }
                self.airports = init.airports;
            }
        }
        self.world_size_m = imported.world_size_m;
        self.native_grid_dim = imported.grid_dim;
        self.native_cell_m = imported.cell_m;
        self.dense = Some(DenseElevation {
            grid_dim: imported.grid_dim,
            cell_m: imported.cell_m,
            elev: imported.elevations,
        });

        let static_objects = imported.obstacles.len();
        for obs in imported.obstacles {
            self.obstacles.insert(obs);
        }
        let road_polylines = imported.roads.len();
        for rd in imported.roads {
            self.roads.insert(rd);
        }

        ImportWrpResponse {
            world_name: world_name.to_string(),
            world_size_m: self.world_size_m,
            grid_dim: imported.grid_dim,
            static_objects,
            road_polylines,
        }
    }

    /// Computes which `512m x 512m` tile coordinates overlapping `[min_x, max_x] x [min_y, max_y]`
    /// are missing from memory (returns empty when dense `.wrp` data is already loaded).
    pub fn missing_tiles_for_bbox(
        &self,
        min_x: f64,
        min_y: f64,
        max_x: f64,
        max_y: f64,
    ) -> Vec<[i32; 2]> {
        if self.world_size_m <= 0.0 || self.dense.is_some() {
            return Vec::new();
        }
        let x0 = (min_x.max(0.0) / TILE_SIZE_M).floor() as i32;
        let y0 = (min_y.max(0.0) / TILE_SIZE_M).floor() as i32;
        let max_tile = ((self.world_size_m - 0.01).max(0.0) / TILE_SIZE_M).floor() as i32;
        let x1 = (max_x.min(self.world_size_m) / TILE_SIZE_M).floor() as i32;
        let y1 = (max_y.min(self.world_size_m) / TILE_SIZE_M).floor() as i32;

        let mut missing = Vec::new();
        for ty in y0.clamp(0, max_tile)..=y1.clamp(0, max_tile) {
            for tx in x0.clamp(0, max_tile)..=x1.clamp(0, max_tile) {
                if !self.tiles.contains_key(&(tx, ty)) {
                    missing.push([tx, ty]);
                }
            }
        }
        missing
    }

    /// Evaluates Arma 3's Real Virtuality split-quad terrain elevation (meters ASL) at `(x, y)`.
    pub fn elev_at(&self, x: f64, y: f64) -> f64 {
        if let Some(ref d) = self.dense
            && d.grid_dim >= 2
            && d.cell_m > 0.0
        {
            let max_i = (d.grid_dim - 1) as f64 - 1e-4;
            let fx = (x / d.cell_m).clamp(0.0, max_i);
            let fy = (y / d.cell_m).clamp(0.0, max_i);
            let ix = fx as usize;
            let iy = fy as usize;
            let dx = fx - ix as f64;
            let dy = fy - iy as f64;
            let z00 = d.elev[iy * d.grid_dim + ix] as f64;
            let z10 = d.elev[iy * d.grid_dim + ix + 1] as f64;
            let z01 = d.elev[(iy + 1) * d.grid_dim + ix] as f64;
            let z11 = d.elev[(iy + 1) * d.grid_dim + ix + 1] as f64;
            return split_quad(z00, z10, z01, z11, dx, dy);
        }

        let tx = (x / TILE_SIZE_M).floor() as i32;
        let ty = (y / TILE_SIZE_M).floor() as i32;
        if let Some(tile) = self.tiles.get(&(tx, ty)) {
            let n = tile.samples_per_axis;
            if n >= 2 && tile.step_m > 0.0 && tile.elev_cm.len() >= n * n {
                let max_i = (n - 1) as f64 - 1e-4;
                let fx = ((x - tile.origin_xy[0]) / tile.step_m).clamp(0.0, max_i);
                let fy = ((y - tile.origin_xy[1]) / tile.step_m).clamp(0.0, max_i);
                let ix = fx as usize;
                let iy = fy as usize;
                let dx = fx - ix as f64;
                let dy = fy - iy as f64;
                let z00 = tile.elev_cm[iy * n + ix] as f64 * 0.01;
                let z10 = tile.elev_cm[iy * n + ix + 1] as f64 * 0.01;
                let z01 = tile.elev_cm[(iy + 1) * n + ix] as f64 * 0.01;
                let z11 = tile.elev_cm[(iy + 1) * n + ix + 1] as f64 * 0.01;
                return split_quad(z00, z10, z01, z11, dx, dy);
            }
        }

        if self.coarse_grid_dim >= 2
            && self.world_size_m > 0.0
            && self.coarse_elev_cm.len() >= self.coarse_grid_dim * self.coarse_grid_dim
        {
            let n = self.coarse_grid_dim;
            let step = self.world_size_m / ((n - 1) as f64);
            let max_i = (n - 1) as f64 - 1e-4;
            let fx = (x / step).clamp(0.0, max_i);
            let fy = (y / step).clamp(0.0, max_i);
            let ix = fx as usize;
            let iy = fy as usize;
            let dx = fx - ix as f64;
            let dy = fy - iy as f64;
            let z00 = self.coarse_elev_cm[iy * n + ix] as f64 * 0.01;
            let z10 = self.coarse_elev_cm[iy * n + ix + 1] as f64 * 0.01;
            let z01 = self.coarse_elev_cm[(iy + 1) * n + ix] as f64 * 0.01;
            let z11 = self.coarse_elev_cm[(iy + 1) * n + ix + 1] as f64 * 0.01;
            return split_quad(z00, z10, z01, z11, dx, dy);
        }

        0.0
    }

    /// Evaluates unit surface normal `[nx, ny, nz]` and slope angle in degrees at `(x, y)`.
    pub fn normal_and_slope(&self, x: f64, y: f64) -> ([f64; 3], f64) {
        let eps = 1.5;
        let zx1 = self.elev_at(x + eps, y);
        let zx0 = self.elev_at(x - eps, y);
        let zy1 = self.elev_at(x, y + eps);
        let zy0 = self.elev_at(x, y - eps);
        let dzdx = (zx1 - zx0) / (2.0 * eps);
        let dzdy = (zy1 - zy0) / (2.0 * eps);
        let nx = -dzdx;
        let ny = -dzdy;
        let nz = 1.0_f64;
        let inv = 1.0 / (nx * nx + ny * ny + nz * nz).sqrt();
        let unz = (nz * inv).clamp(-1.0, 1.0);
        ([nx * inv, ny * inv, unz], unz.acos().to_degrees())
    }

    /// Evaluates surface friction physics at `(x, y)`.
    pub fn surface_at(&self, x: f64, y: f64) -> SurfaceClassPhysics {
        let tx = (x / TILE_SIZE_M).floor() as i32;
        let ty = (y / TILE_SIZE_M).floor() as i32;
        if let Some(tile) = self.tiles.get(&(tx, ty)) {
            let n = tile.samples_per_axis;
            if n >= 2 && tile.step_m > 0.0 && tile.surf_idx.len() >= n * n {
                let ix = (((x - tile.origin_xy[0]) / tile.step_m).round() as isize)
                    .clamp(0, (n - 1) as isize) as usize;
                let iy = (((y - tile.origin_xy[1]) / tile.step_m).round() as isize)
                    .clamp(0, (n - 1) as isize) as usize;
                let code = tile.surf_idx[iy * n + ix];
                if code == 255 {
                    return water_surface();
                }
                if let Some(surf) = self.surfaces.get(code as usize) {
                    return surf.clone();
                }
            }
        }
        if self.elev_at(x, y) < -0.25 {
            return water_surface();
        }
        self.surfaces
            .first()
            .cloned()
            .unwrap_or_else(default_meadow_surface)
    }

    /// Queries all static/mission obstacles within `radius_m` of `(cx, cy)`.
    pub fn query_obstacles(&self, cx: f64, cy: f64, radius_m: f64) -> Vec<StaticObstacle> {
        self.obstacles.query_radius(cx, cy, radius_m)
    }

    /// Queries all road segments intersecting `[min_x, max_x] x [min_y, max_y]`.
    pub fn query_roads_bbox(
        &self,
        min_x: f64,
        min_y: f64,
        max_x: f64,
        max_y: f64,
    ) -> Vec<RoadSegment> {
        self.roads.query_bbox(min_x, min_y, max_x, max_y)
    }

    /// Finds the nearest named settlement/hill to `(x, y)` or formats a compass offset string.
    pub fn nearest_landmark_label(&self, x: f64, y: f64) -> String {
        let mut best: Option<(&WorldLocation, f64)> = None;
        for loc in &self.locations {
            if loc.name.is_empty() {
                continue;
            }
            let d = (loc.pos_xy_asl[0] - x).hypot(loc.pos_xy_asl[1] - y);
            if best.is_none_or(|(_, bd)| d < bd) {
                best = Some((loc, d));
            }
        }
        match best {
            Some((loc, d)) if d <= 450.0 => loc.name.clone(),
            Some((loc, _)) => {
                let dx = x - loc.pos_xy_asl[0];
                let dy = y - loc.pos_xy_asl[1];
                let ang = dx.atan2(dy).to_degrees().rem_euclid(360.0);
                let dirs = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
                let idx = (((ang + 22.5).rem_euclid(360.0)) / 45.0) as usize;
                format!("{} {}", dirs[idx.min(7)], loc.name)
            }
            None => format!("[{x:.0}, {y:.0}]"),
        }
    }

    /// Collects the ordered sequence of named settlements/hills passed within `480m` along `points`.
    pub fn describe_route_landmarks(&self, points: &[[f64; 2]]) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for &[px, py] in points {
            let mut best_name: Option<&str> = None;
            let mut best_d = 480.0;
            for loc in &self.locations {
                if loc.name.is_empty() {
                    continue;
                }
                let d = (loc.pos_xy_asl[0] - px).hypot(loc.pos_xy_asl[1] - py);
                if d < best_d {
                    best_d = d;
                    best_name = Some(&loc.name);
                }
            }
            if let Some(nm) = best_name
                && !out.iter().any(|existing| existing == nm)
            {
                out.push(nm.to_string());
            }
        }
        out
    }

    fn insert_tile(&mut self, mut tile: TerrainTileData) {
        let obstacles = std::mem::take(&mut tile.obstacles);
        let roads = std::mem::take(&mut tile.roads);
        for obs in obstacles {
            self.obstacles.insert(obs);
        }
        for rd in roads {
            self.roads.insert(rd);
        }
        self.tiles.insert((tile.tile_x, tile.tile_y), tile);
    }
}
