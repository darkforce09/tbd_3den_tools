//! Map-agnostic spatial terrain store combining demand-streamed `512m x 512m`
//! engine tiles, per-world SQLite persistence, and optional `.wrp` heightmaps.

use crate::bridge::BridgeCoordinator;
use crate::terrain::cache_db::TerrainCacheDb;
use crate::terrain::wrp_reader::{read_wrp_or_pbo, ImportedWrpData};
use parking_lot::RwLock;
use serde_json::json;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::time::Duration;
use tbd_protocol::subsystems::terrain::{
    AirportInfo, ImportWrpResponse, RoadSegment, StaticObstacle, SurfaceClassPhysics,
    TerrainTileData, WorldInitPayload, WorldInitResponse, WorldLocation,
};
use tbd_protocol::ProtocolError;

/// Side length in world meters of each demand-streamed terrain/obstacle/road tile.
pub const TILE_SIZE_M: f64 = 512.0;

/// Spatial hash cell size in meters for 3D obstacle queries.
const OBSTACLE_CELL_M: f64 = 64.0;

/// Spatial hash cell size in meters for road segment queries.
const ROAD_CELL_M: f64 = 128.0;

struct DenseElevation {
    grid_dim: usize,
    cell_m: f64,
    elev: Vec<f32>,
}

struct WorldData {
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
    obstacles: Vec<StaticObstacle>,
    obstacle_dedup: HashSet<(i64, i64, u8)>,
    obstacle_grid: HashMap<(i32, i32), Vec<usize>>,
    roads: Vec<RoadSegment>,
    road_dedup: HashSet<(i64, i64, i64, i64)>,
    road_grid: HashMap<(i32, i32), Vec<usize>>,
}

impl Default for WorldData {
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
            obstacles: Vec::new(),
            obstacle_dedup: HashSet::new(),
            obstacle_grid: HashMap::new(),
            roads: Vec::new(),
            road_dedup: HashSet::new(),
            road_grid: HashMap::new(),
        }
    }
}

/// Thread-safe map-agnostic terrain, surface, obstacle, and road store.
pub struct WorldTerrainStore {
    cache_db: TerrainCacheDb,
    state: RwLock<WorldData>,
}

impl WorldTerrainStore {
    /// Creates a new [`WorldTerrainStore`] backed by `root_dir/tbd_terrain_cache`.
    pub fn new(root_dir: &Path) -> Self {
        Self {
            cache_db: TerrainCacheDb::new(root_dir),
            state: RwLock::new(WorldData::default()),
        }
    }

    /// Returns `(world_name, world_size_m, cached_tile_count)`.
    pub fn summary(&self) -> (String, f64, usize) {
        let s = self.state.read();
        (s.world_name.clone(), s.world_size_m, s.tiles.len())
    }

    /// Initializes or switches the active world (`terrain.init_world`), restoring any
    /// previously persisted tiles from `tbd_terrain_cache/<world>.db`.
    pub fn init_world(
        &self,
        payload: WorldInitPayload,
    ) -> Result<WorldInitResponse, ProtocolError> {
        self.cache_db.save_world_init(&payload)?;
        let saved_tiles = self.cache_db.load_all_tiles(&payload.world_name)?;

        let mut next = WorldData {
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
            ..WorldData::default()
        };

        for rd in payload.arterial_roads {
            next.insert_road(rd);
        }
        for tile in saved_tiles {
            next.insert_tile(tile);
        }

        let restored = next.tiles.len();
        let loc_cnt = next.locations.len();
        let world_name = next.world_name.clone();
        *self.state.write() = next;

        Ok(WorldInitResponse {
            world_name,
            restored_tiles: restored,
            location_count: loc_cnt,
        })
    }

    /// Uploads and persists a batch of `512m x 512m` tiles (`terrain.upload_tiles`).
    pub fn ingest_tiles(
        &self,
        world_name: &str,
        tiles: Vec<TerrainTileData>,
    ) -> Result<usize, ProtocolError> {
        {
            let mut s = self.state.write();
            if s.world_name.is_empty() {
                s.world_name = world_name.to_string();
                s.world_size_m = 16_384.0;
            }
        }
        if !world_name.is_empty() {
            self.cache_db.save_tiles(world_name, &tiles)?;
        }
        let mut s = self.state.write();
        for tile in tiles {
            s.insert_tile(tile);
        }
        Ok(s.tiles.len())
    }

    /// Bulk-imports an unencrypted `.wrp` or `.pbo` file (`terrain.import_wrp`).
    pub fn import_wrp(
        &self,
        world_name: &str,
        path: &Path,
    ) -> Result<ImportWrpResponse, ProtocolError> {
        let imported: ImportedWrpData = read_wrp_or_pbo(path)?;
        let mut s = self.state.write();
        if s.world_name != world_name {
            *s = WorldData::default();
            s.world_name = world_name.to_string();
            // Restore cached world init metadata (locations/airports) if previously saved.
            if let Ok(Some(init)) = self.cache_db.load_world_init(world_name) {
                s.locations = init.locations;
                if !init.surfaces.is_empty() {
                    s.surfaces = init.surfaces;
                }
                s.airports = init.airports;
            }
        }
        s.world_size_m = imported.world_size_m;
        s.native_grid_dim = imported.grid_dim;
        s.native_cell_m = imported.cell_m;
        s.dense = Some(DenseElevation {
            grid_dim: imported.grid_dim,
            cell_m: imported.cell_m,
            elev: imported.elevations,
        });

        let obj_cnt = imported.obstacles.len();
        for obs in imported.obstacles {
            s.insert_obstacle(obs);
        }
        let road_cnt = imported.roads.len();
        for rd in imported.roads {
            s.insert_road(rd);
        }

        Ok(ImportWrpResponse {
            world_name: world_name.to_string(),
            world_size_m: s.world_size_m,
            grid_dim: imported.grid_dim,
            static_objects: obj_cnt,
            road_polylines: road_cnt,
        })
    }

    /// Ensures world metadata and all `512m x 512m` tiles overlapping `[min_x, max_x] x [min_y, max_y]`
    /// are streamed from live 3DEN when connected and not yet cached.
    pub fn ensure_bbox_loaded(
        &self,
        coordinator: &BridgeCoordinator,
        min_x: f64,
        min_y: f64,
        max_x: f64,
        max_y: f64,
    ) -> Result<(), ProtocolError> {
        self.ensure_world_initialized(coordinator)?;

        let (world_name, world_size, has_dense, missing_coords) = {
            let s = self.state.read();
            if s.world_size_m <= 0.0 || s.dense.is_some() {
                return Ok(());
            }
            let x0 = (min_x.max(0.0) / TILE_SIZE_M).floor() as i32;
            let y0 = (min_y.max(0.0) / TILE_SIZE_M).floor() as i32;
            let max_tile = ((s.world_size_m - 0.01).max(0.0) / TILE_SIZE_M).floor() as i32;
            let x1 = ((max_x.min(s.world_size_m)) / TILE_SIZE_M).floor() as i32;
            let y1 = ((max_y.min(s.world_size_m)) / TILE_SIZE_M).floor() as i32;

            let mut missing = Vec::new();
            for ty in y0.clamp(0, max_tile)..=y1.clamp(0, max_tile) {
                for tx in x0.clamp(0, max_tile)..=x1.clamp(0, max_tile) {
                    if !s.tiles.contains_key(&(tx, ty)) {
                        missing.push([tx, ty]);
                    }
                }
            }
            (
                s.world_name.clone(),
                s.world_size_m,
                s.dense.is_some(),
                missing,
            )
        };

        let _ = (world_size, has_dense);
        if missing_coords.is_empty() || !coordinator.is_eden_live() {
            return Ok(());
        }

        // Cap demand-streaming per query at 64 tiles (16 km^2 corridor) and fetch in batches of 4 tiles.
        let capped: Vec<[i32; 2]> = missing_coords.into_iter().take(64).collect();
        for batch in capped.chunks(4) {
            let val = coordinator.call_sqf(
                "scan_tiles",
                json!({
                    "tiles": batch,
                    "tile_size_m": TILE_SIZE_M,
                    "step_m": 8.0
                }),
                Duration::from_secs(15),
            )?;
            if let Some(arr) = val.get("tiles") {
                let parsed: Vec<TerrainTileData> =
                    serde_json::from_value(arr.clone()).unwrap_or_default();
                if !parsed.is_empty() {
                    self.ingest_tiles(&world_name, parsed)?;
                }
            }
        }

        Ok(())
    }

    /// Ensures `world_meta` is initialized, querying live 3DEN via `collect_world_init` if empty.
    pub fn ensure_world_initialized(
        &self,
        coordinator: &BridgeCoordinator,
    ) -> Result<(), ProtocolError> {
        let needs_init = {
            let s = self.state.read();
            s.world_name.is_empty() || s.world_size_m <= 0.0
        };
        if !needs_init {
            return Ok(());
        }

        if let Some(ctx) = coordinator.latest_context() {
            if !ctx.world_name.is_empty() {
                if let Ok(Some(saved)) = self.cache_db.load_world_init(&ctx.world_name) {
                    let _ = self.init_world(saved)?;
                    return Ok(());
                }
            }
        }

        if coordinator.is_eden_live() {
            let val =
                coordinator.call_sqf("collect_world_init", json!({}), Duration::from_secs(15))?;
            if let Ok(payload) = serde_json::from_value::<WorldInitPayload>(val) {
                let _ = self.init_world(payload)?;
            }
        }
        Ok(())
    }

    /// Evaluates Arma 3's Real Virtuality split-quad terrain elevation (meters ASL) at `(x, y)`.
    pub fn elev_at(&self, x: f64, y: f64) -> f64 {
        let s = self.state.read();
        s.elev_at_inner(x, y)
    }

    /// Evaluates unit surface normal `[nx, ny, nz]` and slope angle in degrees at `(x, y)`.
    pub fn normal_and_slope(&self, x: f64, y: f64) -> ([f64; 3], f64) {
        let s = self.state.read();
        s.normal_and_slope_inner(x, y)
    }

    /// Evaluates surface friction physics at `(x, y)`.
    pub fn surface_at(&self, x: f64, y: f64) -> SurfaceClassPhysics {
        let s = self.state.read();
        s.surface_at_inner(x, y)
    }

    /// Queries all static/mission obstacles whose center or footprint intersects `radius_m` of `(cx, cy)`.
    pub fn query_obstacles(&self, cx: f64, cy: f64, radius_m: f64) -> Vec<StaticObstacle> {
        let s = self.state.read();
        let pad = radius_m + 16.0;
        let gx0 = ((cx - pad) / OBSTACLE_CELL_M).floor() as i32;
        let gx1 = ((cx + pad) / OBSTACLE_CELL_M).floor() as i32;
        let gy0 = ((cy - pad) / OBSTACLE_CELL_M).floor() as i32;
        let gy1 = ((cy + pad) / OBSTACLE_CELL_M).floor() as i32;

        let mut out = Vec::new();
        for gy in gy0..=gy1 {
            for gx in gx0..=gx1 {
                if let Some(indices) = s.obstacle_grid.get(&(gx, gy)) {
                    for &idx in indices {
                        let o = &s.obstacles[idx];
                        let dx = o.pos_xy_asl[0] - cx;
                        let dy = o.pos_xy_asl[1] - cy;
                        let reach = radius_m + o.radius_m;
                        if dx * dx + dy * dy <= reach * reach {
                            out.push(o.clone());
                        }
                    }
                }
            }
        }
        out
    }

    /// Queries all road segments intersecting the `[min_x, max_x] x [min_y, max_y]` bounding box.
    pub fn query_roads_bbox(
        &self,
        min_x: f64,
        min_y: f64,
        max_x: f64,
        max_y: f64,
    ) -> Vec<RoadSegment> {
        let s = self.state.read();
        let gx0 = ((min_x - 20.0) / ROAD_CELL_M).floor() as i32;
        let gx1 = ((max_x + 20.0) / ROAD_CELL_M).floor() as i32;
        let gy0 = ((min_y - 20.0) / ROAD_CELL_M).floor() as i32;
        let gy1 = ((max_y + 20.0) / ROAD_CELL_M).floor() as i32;

        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for gy in gy0..=gy1 {
            for gx in gx0..=gx1 {
                if let Some(indices) = s.road_grid.get(&(gx, gy)) {
                    for &idx in indices {
                        if seen.insert(idx) {
                            let r = &s.roads[idx];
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

    /// Returns a snapshot of `(world_name, world_size_m, locations, airports, roads)`.
    pub fn metadata_snapshot(
        &self,
    ) -> (
        String,
        f64,
        Vec<WorldLocation>,
        Vec<AirportInfo>,
        Vec<RoadSegment>,
    ) {
        let s = self.state.read();
        (
            s.world_name.clone(),
            s.world_size_m,
            s.locations.clone(),
            s.airports.clone(),
            s.roads.clone(),
        )
    }

    /// Finds the nearest named settlement/hill to `(x, y)` or formats a compass offset string.
    pub fn nearest_landmark_label(&self, x: f64, y: f64) -> String {
        let s = self.state.read();
        let mut best: Option<(&WorldLocation, f64)> = None;
        for loc in &s.locations {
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
            None => format!("[{:.0}, {:.0}]", x, y),
        }
    }

    /// Collects the ordered sequence of named settlements/hills passed within `480m` along `points`.
    pub fn describe_route_landmarks(&self, points: &[[f64; 2]]) -> Vec<String> {
        let s = self.state.read();
        let mut out: Vec<String> = Vec::new();
        for &[px, py] in points {
            let mut best_name: Option<&str> = None;
            let mut best_d = 480.0;
            for loc in &s.locations {
                if loc.name.is_empty() {
                    continue;
                }
                let d = (loc.pos_xy_asl[0] - px).hypot(loc.pos_xy_asl[1] - py);
                if d < best_d {
                    best_d = d;
                    best_name = Some(&loc.name);
                }
            }
            if let Some(nm) = best_name {
                if !out.iter().any(|existing| existing == nm) {
                    out.push(nm.to_string());
                }
            }
        }
        out
    }

    /// Executes `f` with read-locked access to fast internal terrain queries (used by tight raycast & Lazy Theta* loops).
    pub fn with_reader<R>(&self, f: impl FnOnce(&TerrainReadView<'_>) -> R) -> R {
        let guard = self.state.read();
        let view = TerrainReadView { data: &guard };
        f(&view)
    }
}

/// Zero-lock-overhead read view into [`WorldTerrainStore`] for tight raycast and pathfinding loops.
pub struct TerrainReadView<'a> {
    data: &'a WorldData,
}

impl TerrainReadView<'_> {
    /// Active world extent in meters.
    pub fn world_size_m(&self) -> f64 {
        self.data.world_size_m
    }

    /// Split-quad elevation in meters ASL at `(x, y)`.
    pub fn elev_at(&self, x: f64, y: f64) -> f64 {
        self.data.elev_at_inner(x, y)
    }

    /// Surface normal and slope angle in degrees at `(x, y)`.
    pub fn normal_and_slope(&self, x: f64, y: f64) -> ([f64; 3], f64) {
        self.data.normal_and_slope_inner(x, y)
    }

    /// Surface physics parameters at `(x, y)`.
    pub fn surface_at(&self, x: f64, y: f64) -> SurfaceClassPhysics {
        self.data.surface_at_inner(x, y)
    }

    /// Iterates obstacles inside spatial hash cell `(gx, gy)` (`64m` grid).
    pub fn cell_obstacles(&self, gx: i32, gy: i32) -> impl Iterator<Item = &StaticObstacle> {
        let obs = &self.data.obstacles;
        self.data
            .obstacle_grid
            .get(&(gx, gy))
            .into_iter()
            .flat_map(|v| v.iter())
            .map(move |&idx| &obs[idx])
    }

    /// Named locations in this world.
    pub fn locations(&self) -> &[WorldLocation] {
        &self.data.locations
    }

    /// All indexed road segments.
    pub fn all_roads(&self) -> &[RoadSegment] {
        &self.data.roads
    }
}

impl WorldData {
    fn insert_tile(&mut self, mut tile: TerrainTileData) {
        let obstacles = std::mem::take(&mut tile.obstacles);
        let roads = std::mem::take(&mut tile.roads);
        for obs in obstacles {
            self.insert_obstacle(obs);
        }
        for rd in roads {
            self.insert_road(rd);
        }
        self.tiles.insert((tile.tile_x, tile.tile_y), tile);
    }

    fn insert_obstacle(&mut self, obs: StaticObstacle) {
        let key = (
            (obs.pos_xy_asl[0] * 5.0).round() as i64,
            (obs.pos_xy_asl[1] * 5.0).round() as i64,
            obs.category as u8,
        );
        if !self.obstacle_dedup.insert(key) {
            return;
        }
        let gx = (obs.pos_xy_asl[0] / OBSTACLE_CELL_M).floor() as i32;
        let gy = (obs.pos_xy_asl[1] / OBSTACLE_CELL_M).floor() as i32;
        let idx = self.obstacles.len();
        self.obstacles.push(obs);
        self.obstacle_grid.entry((gx, gy)).or_default().push(idx);
    }

    fn insert_road(&mut self, rd: RoadSegment) {
        let key = (
            (rd.beg_xy_asl[0] * 2.0).round() as i64,
            (rd.beg_xy_asl[1] * 2.0).round() as i64,
            (rd.end_xy_asl[0] * 2.0).round() as i64,
            (rd.end_xy_asl[1] * 2.0).round() as i64,
        );
        let rev_key = (key.2, key.3, key.0, key.1);
        if self.road_dedup.contains(&key) || self.road_dedup.contains(&rev_key) {
            return;
        }
        self.road_dedup.insert(key);
        let min_gx = (rd.beg_xy_asl[0].min(rd.end_xy_asl[0]) / ROAD_CELL_M).floor() as i32;
        let max_gx = (rd.beg_xy_asl[0].max(rd.end_xy_asl[0]) / ROAD_CELL_M).floor() as i32;
        let min_gy = (rd.beg_xy_asl[1].min(rd.end_xy_asl[1]) / ROAD_CELL_M).floor() as i32;
        let max_gy = (rd.beg_xy_asl[1].max(rd.end_xy_asl[1]) / ROAD_CELL_M).floor() as i32;
        let idx = self.roads.len();
        self.roads.push(rd);
        for gy in min_gy..=max_gy {
            for gx in min_gx..=max_gx {
                self.road_grid.entry((gx, gy)).or_default().push(idx);
            }
        }
    }

    fn elev_at_inner(&self, x: f64, y: f64) -> f64 {
        if let Some(ref d) = self.dense {
            if d.grid_dim >= 2 && d.cell_m > 0.0 {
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

    fn normal_and_slope_inner(&self, x: f64, y: f64) -> ([f64; 3], f64) {
        let eps = 1.5;
        let zx1 = self.elev_at_inner(x + eps, y);
        let zx0 = self.elev_at_inner(x - eps, y);
        let zy1 = self.elev_at_inner(x, y + eps);
        let zy0 = self.elev_at_inner(x, y - eps);
        let dzdx = (zx1 - zx0) / (2.0 * eps);
        let dzdy = (zy1 - zy0) / (2.0 * eps);
        let nx = -dzdx;
        let ny = -dzdy;
        let nz = 1.0_f64;
        let inv = 1.0 / (nx * nx + ny * ny + nz * nz).sqrt();
        let unz = (nz * inv).clamp(-1.0, 1.0);
        ([nx * inv, ny * inv, unz], unz.acos().to_degrees())
    }

    fn surface_at_inner(&self, x: f64, y: f64) -> SurfaceClassPhysics {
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
        if self.elev_at_inner(x, y) < -0.25 {
            return water_surface();
        }
        self.surfaces
            .first()
            .cloned()
            .unwrap_or_else(default_meadow_surface)
    }
}

#[inline]
fn split_quad(z00: f64, z10: f64, z01: f64, z11: f64, dx: f64, dy: f64) -> f64 {
    if dx + dy <= 1.0 {
        z00 + dx * (z10 - z00) + dy * (z01 - z00)
    } else {
        z11 + (1.0 - dx) * (z01 - z11) + (1.0 - dy) * (z10 - z11)
    }
}

fn default_meadow_surface() -> SurfaceClassPhysics {
    SurfaceClassPhysics {
        name: "meadow_grass".to_string(),
        rough: 0.08,
        max_speed_coef: 0.90,
        mu_lat: 0.74,
        is_water: false,
    }
}

fn water_surface() -> SurfaceClassPhysics {
    SurfaceClassPhysics {
        name: "water".to_string(),
        rough: 0.25,
        max_speed_coef: 0.20,
        mu_lat: 0.40,
        is_water: true,
    }
}

fn default_surfaces() -> Vec<SurfaceClassPhysics> {
    vec![
        default_meadow_surface(),
        SurfaceClassPhysics {
            name: "tarmac".to_string(),
            rough: 0.01,
            max_speed_coef: 1.0,
            mu_lat: 0.98,
            is_water: false,
        },
        SurfaceClassPhysics {
            name: "packed_soil".to_string(),
            rough: 0.05,
            max_speed_coef: 0.96,
            mu_lat: 0.82,
            is_water: false,
        },
        SurfaceClassPhysics {
            name: "forest_floor".to_string(),
            rough: 0.12,
            max_speed_coef: 0.80,
            mu_lat: 0.65,
            is_water: false,
        },
        SurfaceClassPhysics {
            name: "mud_rock".to_string(),
            rough: 0.16,
            max_speed_coef: 0.82,
            mu_lat: 0.58,
            is_water: false,
        },
    ]
}
