//! System handling `terrain.*` world initialization, tile caching, `.wrp`/`.pbo` import,
//! map digest, 3D line-of-sight, 360-degree viewshed, and overwatch finding.

use crate::resources::WorldResources;
use crate::systems::{parse_params, to_json_val};
use serde_json::{Value, json};
use std::path::Path;
use std::time::Duration;
use tbd_protocol::messages::terrain::{
    CheckLosRequest, CheckLosResponse, FindOverwatchRequest, ImportWrpRequest, MapDigestRequest,
    TerrainTileData, UploadTilesRequest, UploadTilesResponse, ViewshedRequest, WorldInitPayload,
    WorldInitResponse,
};
use tbd_protocol::{ErrorCode, ProtocolError};
use tbd_terrain::analysis::line_of_sight::resolve_los_queries;
use tbd_terrain::{
    build_map_digest, compute_viewshed, evaluate_los_batch, find_overwatch, read_wrp_or_pbo,
};

/// Dispatches `terrain.*` requests.
pub fn dispatch(
    resources: &WorldResources,
    action: &str,
    params: Value,
) -> Result<Value, ProtocolError> {
    match action {
        "init_world" => {
            let req: WorldInitPayload = parse_params("terrain.init_world", params)?;
            to_json_val(init_world(resources, req)?)
        }
        "upload_tiles" => {
            let req: UploadTilesRequest = parse_params("terrain.upload_tiles", params)?;
            let total = ingest_tiles(resources, &req.world_name, req.tiles)?;
            to_json_val(UploadTilesResponse {
                total_cached_tiles: total,
            })
        }
        "import_wrp" => {
            let req: ImportWrpRequest = parse_params("terrain.import_wrp", params)?;
            let imported = read_wrp_or_pbo(Path::new(&req.path))?;
            let cached_init = resources
                .terrain_cache
                .load_world_init(&req.world_name)
                .ok()
                .flatten();
            let resp = resources.terrain_world.write().apply_wrp_import(
                &req.world_name,
                imported,
                cached_init,
            );
            to_json_val(resp)
        }
        "map_digest" => {
            let req: MapDigestRequest = parse_params("terrain.map_digest", params)?;
            let _ = ensure_world_initialized(resources);
            let world = resources.terrain_world.read();
            to_json_val(build_map_digest(&world, &req))
        }
        "check_los" => {
            let req: CheckLosRequest = parse_params("terrain.check_los", params)?;
            let queries = resolve_los_queries(&req)?;
            let mut min_x = f64::INFINITY;
            let mut min_y = f64::INFINITY;
            let mut max_x = f64::NEG_INFINITY;
            let mut max_y = f64::NEG_INFINITY;
            for q in &queries {
                min_x = min_x.min(q.from_xy[0]).min(q.to_xy[0]);
                min_y = min_y.min(q.from_xy[1]).min(q.to_xy[1]);
                max_x = max_x.max(q.from_xy[0]).max(q.to_xy[0]);
                max_y = max_y.max(q.from_xy[1]).max(q.to_xy[1]);
            }
            if min_x.is_finite() {
                let _ = ensure_bbox_loaded(
                    resources,
                    min_x - 64.0,
                    min_y - 64.0,
                    max_x + 64.0,
                    max_y + 64.0,
                );
            }
            let mut results = {
                let world = resources.terrain_world.read();
                evaluate_los_batch(&world, &queries, req.include_trees)
            };
            if resources.bridge_rpc.is_eden_live() && queries.len() <= 64 {
                let sqf_rays: Vec<[f64; 6]> = queries
                    .iter()
                    .map(|q| {
                        [
                            q.from_xy[0],
                            q.from_xy[1],
                            q.observer_h_agl,
                            q.to_xy[0],
                            q.to_xy[1],
                            q.target_h_agl,
                        ]
                    })
                    .collect();
                if let Ok(eng) = resources.bridge_rpc.call_sqf(
                    "check_los",
                    json!({
                        "rays": sqf_rays,
                        "include_trees": req.include_trees
                    }),
                    Duration::from_secs(6),
                ) && let Some(arr) = eng.get("results").and_then(|v| v.as_array())
                {
                    for (r_out, eng_item) in results.iter_mut().zip(arr.iter()) {
                        if let Some(clear) = eng_item.get("clear").and_then(|v| v.as_bool()) {
                            r_out.clear = clear;
                        }
                        if let Some(vis) = eng_item.get("visibility").and_then(|v| v.as_f64()) {
                            r_out.visibility = vis;
                        }
                        if let Some(bt) = eng_item.get("blocker_type").and_then(|v| v.as_str()) {
                            r_out.blocker_type = bt.to_string();
                        }
                        if let Some(bm) = eng_item.get("blocker_model").and_then(|v| v.as_str())
                            && !bm.is_empty()
                        {
                            r_out.blocker_name = bm.to_string();
                        }
                        if let Some(hp) = eng_item.get("hit_pos_asl").and_then(|v| v.as_array())
                            && hp.len() >= 3
                        {
                            r_out.hit_pos_asl = [
                                hp[0].as_f64().unwrap_or(r_out.hit_pos_asl[0]),
                                hp[1].as_f64().unwrap_or(r_out.hit_pos_asl[1]),
                                hp[2].as_f64().unwrap_or(r_out.hit_pos_asl[2]),
                            ];
                        }
                        r_out.source = "engine_and_cache".to_string();
                    }
                }
            }
            to_json_val(CheckLosResponse { results })
        }
        "viewshed" => {
            let req: ViewshedRequest = parse_params("terrain.viewshed", params)?;
            let r = req.max_range_m.clamp(50.0, 3000.0);
            let _ = ensure_bbox_loaded(
                resources,
                req.observer_xy[0] - r,
                req.observer_xy[1] - r,
                req.observer_xy[0] + r,
                req.observer_xy[1] + r,
            );
            let resp = {
                let world = resources.terrain_world.read();
                compute_viewshed(&world, &req)
            };
            to_json_val(resp)
        }
        "find_overwatch" => {
            let req: FindOverwatchRequest = parse_params("terrain.find_overwatch", params)?;
            let max_r = req.max_range_m.clamp(100.0, 3500.0);
            let _ = ensure_bbox_loaded(
                resources,
                req.target_xy[0] - max_r,
                req.target_xy[1] - max_r,
                req.target_xy[0] + max_r,
                req.target_xy[1] + max_r,
            );
            let resp = {
                let world = resources.terrain_world.read();
                find_overwatch(&world, &req)
            };
            if req.mark_in_eden && !resp.positions.is_empty() && resources.bridge_rpc.is_eden_live()
            {
                let markers: Vec<_> = resp
                    .positions
                    .iter()
                    .enumerate()
                    .map(|(i, p)| {
                        json!({
                            "x": p.pos_xy_asl[0],
                            "y": p.pos_xy_asl[1],
                            "shape": "ICON",
                            "marker_type": "mil_triangle",
                            "color": "ColorWEST",
                            "text": format!("OW#{} {:.0}m ({}/5)", i + 1, p.range_m, p.hard_los_aimpoints),
                            "a": 0.85,
                            "b": 0.85,
                            "angle_deg": 0.0,
                            "alpha": 0.92
                        })
                    })
                    .collect();
                let _ = resources.bridge_rpc.call_sqf(
                    "draw_overlay",
                    json!({
                        "clear_existing": false,
                        "markers": markers,
                        "polylines": [],
                        "comments": [],
                        "notification": format!("AI Bridge: Marked {} overwatch positions", markers.len())
                    }),
                    Duration::from_secs(6),
                );
            }
            to_json_val(resp)
        }
        other => Err(ProtocolError::new(
            ErrorCode::UnknownAction,
            format!("unknown terrain action '{other}'"),
        )),
    }
}

/// Initializes `TerrainWorld` from `payload`, saving metadata and hydrating previously cached tiles.
pub fn init_world(
    resources: &WorldResources,
    payload: WorldInitPayload,
) -> Result<WorldInitResponse, ProtocolError> {
    let world_name = payload.world_name.clone();
    let _ = resources.terrain_cache.save_world_init(&payload);
    let cached_tiles = resources
        .terrain_cache
        .load_all_tiles(&world_name)
        .unwrap_or_default();
    let resp = resources
        .terrain_world
        .write()
        .apply_world_init(payload, cached_tiles);
    Ok(resp)
}

/// Persists `tiles` into SQLite and merges them into `TerrainWorld`.
pub fn ingest_tiles(
    resources: &WorldResources,
    world_name: &str,
    tiles: Vec<TerrainTileData>,
) -> Result<usize, ProtocolError> {
    let _ = resources.terrain_cache.save_tiles(world_name, &tiles);
    let total = resources
        .terrain_world
        .write()
        .ingest_tiles(world_name, tiles);
    Ok(total)
}

/// Ensures the active 3DEN world metadata is loaded into `TerrainWorld` (querying SQF if live).
pub fn ensure_world_initialized(resources: &WorldResources) -> Result<(), ProtocolError> {
    if !resources.terrain_world.read().world_name().is_empty() {
        return Ok(());
    }
    if !resources.bridge_rpc.is_eden_live() {
        return Ok(());
    }
    let val =
        resources
            .bridge_rpc
            .call_sqf("collect_world_init", json!({}), Duration::from_secs(12))?;
    if let Ok(payload) = serde_json::from_value::<WorldInitPayload>(val) {
        let _ = init_world(resources, payload);
    }
    Ok(())
}

/// Lazily streams any uncached `512m x 512m` tiles overlapping `[min_x, max_x] x [min_y, max_y]`
/// from live 3DEN SQF into `TerrainWorld` and `WorldTileCache`.
pub fn ensure_bbox_loaded(
    resources: &WorldResources,
    min_x: f64,
    min_y: f64,
    max_x: f64,
    max_y: f64,
) -> Result<(), ProtocolError> {
    let _ = ensure_world_initialized(resources);
    let (world_name, missing) = {
        let world = resources.terrain_world.read();
        (
            world.world_name().to_string(),
            world.missing_tiles_for_bbox(min_x, min_y, max_x, max_y),
        )
    };
    if missing.is_empty() || !resources.bridge_rpc.is_eden_live() {
        return Ok(());
    }

    for batch in missing.chunks(4) {
        let val = resources.bridge_rpc.call_sqf(
            "scan_tiles",
            json!({ "tiles": batch }),
            Duration::from_secs(15),
        )?;
        if let Some(arr) = val.get("tiles")
            && let Ok(tiles) = serde_json::from_value::<Vec<TerrainTileData>>(arr.clone())
        {
            let _ = ingest_tiles(resources, &world_name, tiles);
        }
    }
    Ok(())
}
