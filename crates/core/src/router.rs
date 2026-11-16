//! Request router connecting `core.*`, `chunk.*`, `db.*`, and the AI Bridge &
//! Tactical Planning subsystems (`ai_bridge.*`, `terrain.*`, `mobility.*`,
//! `editor.*`, `assets.*`, `vision.*`, `session.*`).

use crate::bridge::{BridgeCoordinator, LoopbackServer};
use crate::callback::CallbackBridge;
use crate::chunk_store::ChunkStore;
use crate::db::{DbConfig, DbManager};
use crate::subsystems_impl::{
    AiBridgeSubsystemHandler, AssetsSubsystemHandler, EditorSubsystemHandler,
    MobilitySubsystemHandler, SessionSubsystemHandler, TerrainSubsystemHandler,
    VisionSubsystemHandler,
};
use crate::terrain::WorldTerrainStore;
use parking_lot::RwLock;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;
use tbd_protocol::subsystems::{
    RESERVED_STEP2_SUBSYSTEMS, SUBSYSTEM_CHUNK, SUBSYSTEM_CORE, SUBSYSTEM_DB,
};
use tbd_protocol::{
    unquote_rv_arg, ChunkFetchRequest, CorePingResponse, ErrorCode, ProtocolError, RequestEnvelope,
    ResponseEnvelope, SubsystemHandler, DEFAULT_CHUNK_BYTE_LIMIT, PROTOCOL_VERSION,
};

/// Result produced by [`Runtime::dispatch_args`] and [`Runtime::dispatch_single`].
#[derive(Debug, Clone)]
pub struct DispatchOutcome {
    /// Serialized payload to copy into Arma 3's C `output` buffer.
    pub output: String,
    /// Return code surfaced as `_ret select 1` by `RVExtensionArgs` (`0` = success, `1` = error).
    pub return_code: i32,
}

/// Central extension runtime holding subsystems, terrain cache, loopback HTTP/MCP bridge,
/// chunk transfer cache, and engine callback bridge.
pub struct Runtime {
    extension_version: String,
    db: Arc<DbManager>,
    terrain: Arc<WorldTerrainStore>,
    bridge: Arc<BridgeCoordinator>,
    http_server: LoopbackServer,
    chunks: ChunkStore,
    callbacks: CallbackBridge,
    subsystems: RwLock<HashMap<&'static str, Arc<dyn SubsystemHandler>>>,
}

impl Default for Runtime {
    fn default() -> Self {
        Self::new(DbConfig::default())
    }
}

impl Drop for Runtime {
    fn drop(&mut self) {
        self.http_server.stop();
    }
}

impl Runtime {
    /// Creates a new [`Runtime`] with `db` plus all AI Bridge & Tactical Planning subsystems
    /// (`ai_bridge`, `terrain`, `mobility`, `editor`, `assets`, `vision`, `session`) registered.
    pub fn new(db_config: DbConfig) -> Self {
        let (rt, _) = Self::build_parts(db_config, true);
        rt
    }

    /// Creates a shared [`Arc<Runtime>`] with weak back-reference wired into [`AiBridgeSubsystemHandler`]
    /// so `ai_bridge.configure` can dynamically start and rebind the loopback HTTP/MCP listener.
    pub fn new_arc(db_config: DbConfig) -> Arc<Self> {
        let (rt, ai_handler) = Self::build_parts(db_config, true);
        let arc = Arc::new(rt);
        if let Some(h) = ai_handler {
            h.bind_runtime(Arc::downgrade(&arc));
        }
        arc
    }

    /// Creates a minimal [`Runtime`] with only `db` registered (used in unit tests verifying
    /// [`ErrorCode::SubsystemUnavailable`] behavior for unregistered subsystems).
    pub fn new_db_only(db_config: DbConfig) -> Self {
        let (rt, _) = Self::build_parts(db_config, false);
        rt
    }

    fn build_parts(
        db_config: DbConfig,
        register_ai_suite: bool,
    ) -> (Self, Option<Arc<AiBridgeSubsystemHandler>>) {
        let root_dir = db_config.root_dir.clone();
        let db = Arc::new(DbManager::new(db_config));
        let callbacks = CallbackBridge::new();
        let bridge = Arc::new(BridgeCoordinator::new(callbacks.clone()));
        let terrain = Arc::new(WorldTerrainStore::new(&root_dir));

        let mut map: HashMap<&'static str, Arc<dyn SubsystemHandler>> = HashMap::new();
        map.insert(SUBSYSTEM_DB, db.clone());

        let mut ai_ref = None;
        if register_ai_suite {
            let ai_handler = Arc::new(AiBridgeSubsystemHandler::new(
                bridge.clone(),
                terrain.clone(),
            ));
            let terrain_handler = Arc::new(TerrainSubsystemHandler::new(
                terrain.clone(),
                bridge.clone(),
            ));
            let mobility_handler = Arc::new(MobilitySubsystemHandler::new(
                terrain.clone(),
                bridge.clone(),
            ));
            let editor_handler = Arc::new(EditorSubsystemHandler::new(
                db.clone(),
                terrain.clone(),
                bridge.clone(),
            ));
            let assets_handler = Arc::new(AssetsSubsystemHandler::new(bridge.clone()));
            let vision_handler = Arc::new(VisionSubsystemHandler::new(bridge.clone()));
            let cb_clone = callbacks.clone();
            let session_handler = Arc::new(SessionSubsystemHandler::new(
                bridge.clone(),
                terrain.clone(),
                move || cb_clone.is_registered(),
            ));

            map.insert(ai_handler.namespace(), ai_handler.clone());
            map.insert(terrain_handler.namespace(), terrain_handler);
            map.insert(mobility_handler.namespace(), mobility_handler);
            map.insert(editor_handler.namespace(), editor_handler);
            map.insert(assets_handler.namespace(), assets_handler);
            map.insert(vision_handler.namespace(), vision_handler);
            map.insert(session_handler.namespace(), session_handler);
            ai_ref = Some(ai_handler);
        }

        let rt = Self {
            extension_version: env!("CARGO_PKG_VERSION").to_string(),
            db,
            terrain,
            bridge,
            http_server: LoopbackServer::new(),
            chunks: ChunkStore::new(),
            callbacks,
            subsystems: RwLock::new(map),
        };
        (rt, ai_ref)
    }

    /// Registers an additional or custom [`SubsystemHandler`].
    pub fn register_subsystem(&self, handler: Arc<dyn SubsystemHandler>) {
        self.subsystems.write().insert(handler.namespace(), handler);
    }

    /// Returns a handle to the asynchronous [`CallbackBridge`].
    pub fn callbacks(&self) -> &CallbackBridge {
        &self.callbacks
    }

    /// Returns the shared [`BridgeCoordinator`].
    pub fn bridge(&self) -> &Arc<BridgeCoordinator> {
        &self.bridge
    }

    /// Returns the shared [`WorldTerrainStore`].
    pub fn terrain(&self) -> &Arc<WorldTerrainStore> {
        &self.terrain
    }

    /// Returns the embedded [`LoopbackServer`].
    pub fn http_server(&self) -> &LoopbackServer {
        &self.http_server
    }

    /// Returns the crate version string exposed via `RVExtensionVersion`.
    pub fn version(&self) -> &str {
        &self.extension_version
    }

    /// Returns the sorted list of registered subsystem namespaces (including `core` and `chunk`).
    pub fn registered_subsystems(&self) -> Vec<String> {
        let mut subsystems: Vec<String> =
            vec![SUBSYSTEM_CORE.to_string(), SUBSYSTEM_CHUNK.to_string()];
        subsystems.extend(self.subsystems.read().keys().map(|k| (*k).to_string()));
        subsystems.sort();
        subsystems.dedup();
        subsystems
    }

    /// Dispatches `<subsystem>.<action>` directly and returns the unchunked JSON `Value`
    /// (used by the loopback HTTP, OpenAPI, and MCP JSON-RPC servers).
    pub fn dispatch_direct(&self, method: &str, params: Value) -> Result<Value, ProtocolError> {
        let Some((namespace, action)) = method.trim().split_once('.') else {
            return Err(ProtocolError::new(
                ErrorCode::InvalidRequest,
                format!("method '{method}' must follow '<subsystem>.<action>' format"),
            ));
        };

        match namespace {
            SUBSYSTEM_CORE => self.handle_core(action),
            SUBSYSTEM_CHUNK => Err(ProtocolError::new(
                ErrorCode::UnknownAction,
                format!(
                    "unsupported chunk action '{action}' (use 'chunk.fetch' via RVExtensionArgs)"
                ),
            )),
            other => {
                let handler = self.subsystems.read().get(other).cloned();
                if let Some(h) = handler {
                    h.dispatch(action, params)
                } else if RESERVED_STEP2_SUBSYSTEMS.contains(&other) {
                    Err(ProtocolError::new(
                        ErrorCode::SubsystemUnavailable,
                        format!("subsystem '{other}' is not registered in this session"),
                    ))
                } else {
                    Err(ProtocolError::new(
                        ErrorCode::UnknownSubsystem,
                        format!("unknown subsystem '{other}'"),
                    ))
                }
            }
        }
    }

    /// Handles single-string `RVExtension(output, output_size, function)` calls.
    ///
    /// Supports bare `"version"` / `"ping"` probes or a serialized JSON [`RequestEnvelope`].
    pub fn dispatch_single(&self, raw_input: &str, max_output_bytes: usize) -> DispatchOutcome {
        let trimmed = raw_input.trim();
        if trimmed.is_empty() {
            return self.error_outcome(
                ErrorCode::EmptyCommand,
                "request string must not be empty",
                None,
            );
        }

        if trimmed == "version" {
            return DispatchOutcome {
                output: self.extension_version.clone(),
                return_code: 0,
            };
        }

        if trimmed == "ping" {
            return self.dispatch_method(
                "core.ping",
                Value::Object(Default::default()),
                None,
                max_output_bytes,
            );
        }

        match serde_json::from_str::<RequestEnvelope>(trimmed) {
            Ok(env) => {
                self.dispatch_method(&env.method, env.params, env.request_id, max_output_bytes)
            }
            Err(err) => self.error_outcome(
                ErrorCode::InvalidRequest,
                format!("invalid JSON request envelope: {err}"),
                None,
            ),
        }
    }

    /// Handles structured `RVExtensionArgs(output, output_size, function, argv, argc)` calls.
    ///
    /// `raw_args` are raw C strings from Arma 3 (automatically unquoted via [`unquote_rv_arg`]).
    pub fn dispatch_args(
        &self,
        method: &str,
        raw_args: &[&str],
        max_output_bytes: usize,
    ) -> DispatchOutcome {
        let trimmed_method = method.trim();
        if trimmed_method.is_empty() {
            return self.error_outcome(ErrorCode::EmptyCommand, "method must not be empty", None);
        }

        if trimmed_method == "chunk.fetch" {
            return self.handle_chunk_fetch(raw_args);
        }

        let params = match parse_rv_params(raw_args) {
            Ok(val) => val,
            Err(err) => return self.error_outcome(err.code, err.message, None),
        };

        self.dispatch_method(trimmed_method, params, None, max_output_bytes)
    }

    fn handle_chunk_fetch(&self, raw_args: &[&str]) -> DispatchOutcome {
        let parsed_req = parse_chunk_fetch_args(raw_args);

        match parsed_req.and_then(|req| self.chunks.fetch(&req.transfer_id, req.index)) {
            Ok(raw_chunk) => DispatchOutcome {
                output: raw_chunk,
                return_code: 0,
            },
            Err(err) => self.error_outcome(err.code, err.message, None),
        }
    }

    fn dispatch_method(
        &self,
        method: &str,
        params: Value,
        request_id: Option<String>,
        max_output_bytes: usize,
    ) -> DispatchOutcome {
        match self.dispatch_direct(method, params) {
            Ok(data) => self.encode_success(data, request_id, max_output_bytes),
            Err(err) => self.error_outcome(err.code, err.message, request_id),
        }
    }

    fn handle_core(&self, action: &str) -> Result<Value, ProtocolError> {
        match action {
            "ping" | "version" => {
                let schema_version = self.db.schema_version()?;
                let resp = CorePingResponse {
                    extension_version: self.extension_version.clone(),
                    protocol_version: PROTOCOL_VERSION,
                    database_schema_version: schema_version,
                    subsystems: self.registered_subsystems(),
                };
                serde_json::to_value(resp)
                    .map_err(|e| ProtocolError::new(ErrorCode::InternalError, e.to_string()))
            }
            other => Err(ProtocolError::new(
                ErrorCode::UnknownAction,
                format!("unknown core action '{other}'"),
            )),
        }
    }

    fn encode_success(
        &self,
        data: Value,
        request_id: Option<String>,
        max_output_bytes: usize,
    ) -> DispatchOutcome {
        let safe_budget = max_output_bytes
            .saturating_sub(1)
            .clamp(256, DEFAULT_CHUNK_BYTE_LIMIT);

        let inline_env = ResponseEnvelope::ok(data.clone(), request_id.clone());
        let inline_json = match serde_json::to_string(&inline_env) {
            Ok(s) => s,
            Err(e) => {
                return self.error_outcome(
                    ErrorCode::InternalError,
                    format!("response serialization failed: {e}"),
                    request_id,
                );
            }
        };

        if inline_json.len() <= safe_budget {
            return DispatchOutcome {
                output: inline_json,
                return_code: 0,
            };
        }

        let data_json = match serde_json::to_string(&data) {
            Ok(s) => s,
            Err(e) => {
                return self.error_outcome(
                    ErrorCode::InternalError,
                    format!("chunk payload serialization failed: {e}"),
                    request_id,
                );
            }
        };

        let descriptor = self.chunks.stage(data_json, safe_budget);
        let chunked_env = ResponseEnvelope::chunked(descriptor, request_id);
        let output = serde_json::to_string(&chunked_env).unwrap_or_else(|_| {
            r#"{"protocol_version":1,"ok":false,"status":"error","error":{"code":"internal_error","message":"chunk header serialization failed"}}"#.to_string()
        });
        DispatchOutcome {
            output,
            return_code: 0,
        }
    }

    fn error_outcome(
        &self,
        code: ErrorCode,
        message: impl Into<String>,
        request_id: Option<String>,
    ) -> DispatchOutcome {
        let env = ResponseEnvelope::err(code, message, request_id);
        let output = serde_json::to_string(&env).unwrap_or_else(|_| {
            r#"{"protocol_version":1,"ok":false,"status":"error","error":{"code":"internal_error","message":"error serialization failed"}}"#.to_string()
        });
        DispatchOutcome {
            output,
            return_code: 1,
        }
    }
}

fn parse_rv_params(raw_args: &[&str]) -> Result<Value, ProtocolError> {
    if raw_args.is_empty() {
        return Ok(json!({}));
    }
    let unquoted = unquote_rv_arg(raw_args[0]);
    let trimmed = unquoted.trim();
    if trimmed.is_empty() {
        return Ok(json!({}));
    }
    serde_json::from_str::<Value>(trimmed).map_err(|e| {
        ProtocolError::new(
            ErrorCode::InvalidRequest,
            format!("argument 0 must be valid JSON: {e}"),
        )
    })
}

fn parse_chunk_fetch_args(raw_args: &[&str]) -> Result<ChunkFetchRequest, ProtocolError> {
    if raw_args.len() >= 2 {
        let transfer_id = unquote_rv_arg(raw_args[0]).into_owned();
        let index_str = unquote_rv_arg(raw_args[1]);
        let index = index_str.trim().parse::<usize>().map_err(|e| {
            ProtocolError::new(
                ErrorCode::InvalidArguments,
                format!("invalid chunk index: {e}"),
            )
        })?;
        Ok(ChunkFetchRequest { transfer_id, index })
    } else if raw_args.len() == 1 {
        let unquoted = unquote_rv_arg(raw_args[0]);
        serde_json::from_str::<ChunkFetchRequest>(&unquoted).map_err(|e| {
            ProtocolError::new(
                ErrorCode::InvalidArguments,
                format!("invalid chunk.fetch JSON: {e}"),
            )
        })
    } else {
        Err(ProtocolError::new(
            ErrorCode::InvalidArguments,
            "chunk.fetch requires [transfer_id, index] or a JSON object",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpStream;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};
    use tbd_protocol::subsystems::ai_bridge::{AskAiCursorContext, AskAiEvent, LocalCoverSummary};
    use tbd_protocol::subsystems::editor::SelectedCounts;
    use tbd_protocol::subsystems::mobility::{
        ForceElementInput, RaceMatrixRequest, RaceObjectiveInput, RouteMode,
    };
    use tbd_protocol::subsystems::terrain::{
        ObstacleCategory, RoadSegment, StaticObstacle, TerrainTileData, UploadTilesRequest,
        WorldInitPayload, WorldLocation,
    };
    use tbd_protocol::ResponseStatus;

    static ROUTER_TEST_ID: AtomicU64 = AtomicU64::new(1);

    struct TempWorkspaceDir(PathBuf);

    impl TempWorkspaceDir {
        fn new() -> Self {
            let id = ROUTER_TEST_ID.fetch_add(1, Ordering::Relaxed);
            let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../target/test-runs")
                .join(format!("router_{}_{}", std::process::id(), id));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
    }

    impl Drop for TempWorkspaceDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn roundtrips_large_unicode_composition_via_universal_router_chunking() {
        let tmp = TempWorkspaceDir::new();
        let runtime = Runtime::new(DbConfig {
            root_dir: tmp.0.clone(),
            max_db_bytes: 64 * 1024 * 1024,
        });

        let large_comp = format!(
            r#"["TBD_V2",["Darkforce","2026-11-16","500 Objects"],"{}"]"#,
            "Ümlaut_€_🎯_Object_".repeat(1500)
        );
        assert!(large_comp.len() > 25_000);

        let write_json = serde_json::to_string(&json!({
            "path": "MegaBases/Outpost_Alpha",
            "data": large_comp,
        }))
        .unwrap();
        let arma_quoted_write = format!("\"{}\"", write_json.replace('"', "\"\""));

        let write_out = runtime.dispatch_args("db.write", &[&arma_quoted_write], 10_240);
        assert_eq!(write_out.return_code, 0);
        let write_env: ResponseEnvelope = serde_json::from_str(&write_out.output).unwrap();
        assert!(write_env.ok);
        assert_eq!(write_env.status, ResponseStatus::Ok);

        let read_json = r#"{""path"":""MegaBases/Outpost_Alpha""}"#;
        let arma_quoted_read = format!("\"{read_json}\"");
        let read_out = runtime.dispatch_args("db.read", &[&arma_quoted_read], 10_240);
        assert_eq!(read_out.return_code, 0);

        let read_env: ResponseEnvelope = serde_json::from_str(&read_out.output).unwrap();
        assert!(read_env.ok);
        assert_eq!(read_env.status, ResponseStatus::Chunked);
        let transfer = read_env.transfer.expect("chunked descriptor present");
        assert!(transfer.chunk_count >= 3);

        let mut reassembled = String::new();
        for idx in 0..transfer.chunk_count {
            let quoted_id = format!("\"{}\"", transfer.transfer_id);
            let idx_str = idx.to_string();
            let chunk_out = runtime.dispatch_args("chunk.fetch", &[&quoted_id, &idx_str], 10_240);
            assert_eq!(chunk_out.return_code, 0);
            assert!(chunk_out.output.len() <= DEFAULT_CHUNK_BYTE_LIMIT);
            reassembled.push_str(&chunk_out.output);
        }
        assert_eq!(reassembled.len(), transfer.total_bytes);

        let decoded_data: Value =
            serde_json::from_str(&reassembled).expect("reassembled chunks form valid JSON");
        assert_eq!(decoded_data["path"], "MegaBases/Outpost_Alpha");
        assert_eq!(decoded_data["data"], large_comp);
    }

    #[test]
    fn reports_reserved_step2_subsystems_as_unavailable_until_registered() {
        let tmp = TempWorkspaceDir::new();
        let runtime = Runtime::new_db_only(DbConfig {
            root_dir: tmp.0.clone(),
            max_db_bytes: 1024 * 1024,
        });

        for ns in [
            "ai_bridge",
            "editor",
            "terrain",
            "mobility",
            "assets",
            "vision",
            "session",
        ] {
            let method = format!("{ns}.status");
            let out = runtime.dispatch_args(&method, &[], 10_240);
            assert_eq!(out.return_code, 1);
            let env: ResponseEnvelope = serde_json::from_str(&out.output).unwrap();
            assert_eq!(env.error.unwrap().code, ErrorCode::SubsystemUnavailable);
        }

        let unknown = runtime.dispatch_args("nonexistent.action", &[], 10_240);
        let env: ResponseEnvelope = serde_json::from_str(&unknown.output).unwrap();
        assert_eq!(env.error.unwrap().code, ErrorCode::UnknownSubsystem);
    }

    #[test]
    fn terrain_los_overwatch_and_mobility_solve_end_to_end_on_synthetic_world() {
        let tmp = TempWorkspaceDir::new();
        let rt = Runtime::new_arc(DbConfig {
            root_dir: tmp.0.clone(),
            max_db_bytes: 16 * 1024 * 1024,
        });

        // Build a synthetic 2048m x 2048m world with a central ridge at x=1024m,
        // a building cluster, a highway, and two settlements.
        let init = WorldInitPayload {
            world_name: "SyntheticTestIsland".into(),
            world_size_m: 2048.0,
            native_grid_dim: 256,
            native_cell_m: 8.0,
            coarse_grid_dim: 0,
            coarse_elev_cm: Vec::new(),
            locations: vec![
                WorldLocation {
                    config_id: "TownWest".into(),
                    name: "Westport".into(),
                    kind: "NameCity".into(),
                    pos_xy_asl: [300.0, 512.0, 15.0],
                    radius_a_m: 150.0,
                    radius_b_m: 150.0,
                },
                WorldLocation {
                    config_id: "TownEast".into(),
                    name: "Eastburg".into(),
                    kind: "NameCity".into(),
                    pos_xy_asl: [1700.0, 512.0, 15.0],
                    radius_a_m: 150.0,
                    radius_b_m: 150.0,
                },
            ],
            surfaces: Vec::new(),
            airports: Vec::new(),
            arterial_roads: vec![RoadSegment {
                road_type: "MAIN ROAD".into(),
                width_m: 9.0,
                is_bridge: true,
                beg_xy_asl: [200.0, 512.0, 15.0],
                end_xy_asl: [1800.0, 512.0, 15.0],
            }],
        };
        rt.dispatch_direct("terrain.init_world", serde_json::to_value(init).unwrap())
            .unwrap();

        // Upload 4x4 = 16 tiles with a 45m ridge at x=1024m (except a low pass near y=512m).
        let mut tiles = Vec::new();
        let n = 65_usize; // 512 / 8 + 1
        for ty in 0..4 {
            for tx in 0..4 {
                let ox = tx as f64 * 512.0;
                let oy = ty as f64 * 512.0;
                let mut elev_cm = Vec::with_capacity(n * n);
                let surf_idx = vec![0_u8; n * n];
                for iy in 0..n {
                    let wy = oy + iy as f64 * 8.0;
                    for ix in 0..n {
                        let wx = ox + ix as f64 * 8.0;
                        // High ridge north of y=700 along x=1024; gentle valley along y=512.
                        let ridge = if wy > 700.0 {
                            48.0 * (-((wx - 1024.0) / 140.0).powi(2)).exp()
                        } else {
                            0.0
                        };
                        let z = 15.0 + ridge;
                        elev_cm.push((z * 100.0).round() as i32);
                    }
                }
                let obstacles = if tx == 1 && ty == 1 {
                    vec![StaticObstacle {
                        id: 1,
                        category: ObstacleCategory::Building,
                        name: "Land_Warehouse".into(),
                        pos_xy_asl: [700.0, 700.0, 15.0],
                        radius_m: 12.0,
                        phys_radius_m: 11.0,
                        height_m: 10.0,
                        yaw_deg: 0.0,
                        enterable_positions: 8,
                    }]
                } else {
                    Vec::new()
                };
                tiles.push(TerrainTileData {
                    tile_x: tx,
                    tile_y: ty,
                    origin_xy: [ox, oy],
                    step_m: 8.0,
                    samples_per_axis: n,
                    elev_cm,
                    surf_idx,
                    roads: Vec::new(),
                    obstacles,
                });
            }
        }
        rt.dispatch_direct(
            "terrain.upload_tiles",
            serde_json::to_value(UploadTilesRequest {
                world_name: "SyntheticTestIsland".into(),
                tiles,
            })
            .unwrap(),
        )
        .unwrap();

        // 1. LOS across the northern 48m ridge must be blocked by terrain; LOS along southern valley is clear!
        let los_blocked = rt
            .dispatch_direct(
                "terrain.check_los",
                json!({ "from_xy": [750.0, 1200.0], "to_xy": [1300.0, 1200.0] }),
            )
            .unwrap();
        assert_eq!(los_blocked["results"][0]["clear"], false);
        assert_eq!(los_blocked["results"][0]["blocker_type"], "terrain");

        let los_bldg = rt
            .dispatch_direct(
                "terrain.check_los",
                json!({ "from_xy": [650.0, 700.0], "to_xy": [750.0, 700.0] }),
            )
            .unwrap();
        assert_eq!(los_bldg["results"][0]["clear"], false);
        assert_eq!(los_bldg["results"][0]["blocker_type"], "building");

        let los_clear = rt
            .dispatch_direct(
                "terrain.check_los",
                json!({ "from_xy": [400.0, 512.0], "to_xy": [1400.0, 512.0] }),
            )
            .unwrap();
        assert_eq!(los_clear["results"][0]["clear"], true);

        // 2. Overwatch finder around [1300, 1100] should discover positions on the elevated ridge!
        let ow = rt
            .dispatch_direct(
                "terrain.find_overwatch",
                json!({ "target_xy": [1300.0, 1100.0], "min_range_m": 150.0, "max_range_m": 550.0, "top_k": 4 }),
            )
            .unwrap();
        assert!(!ow["positions"].as_array().unwrap().is_empty());

        // 3. Mobility route around the warehouse obstacle & along the highway + race matrix + clash points!
        let route = rt
            .dispatch_direct(
                "mobility.solve_route",
                json!({
                    "class_name": "B_MRAP_01_F",
                    "start_xy": [250.0, 512.0],
                    "goal_xy": [1650.0, 512.0],
                    "mode": "terrain",
                    "compare_road_baseline": true
                }),
            )
            .unwrap();
        assert_eq!(route["reachable"], true);
        assert!(route["distance_m"].as_f64().unwrap() >= 1350.0);
        assert!(route["lead_boots_s"].as_f64().unwrap() > 20.0);

        let race = rt
            .dispatch_direct(
                "mobility.race_matrix",
                serde_json::to_value(RaceMatrixRequest {
                    side_a_forces: vec![ForceElementInput {
                        label: "West MRAP".into(),
                        side: "WEST".into(),
                        class_name: "B_MRAP_01_F".into(),
                        physics_override: None,
                        start_xy: [250.0, 512.0],
                        count: 2,
                    }],
                    side_b_forces: vec![ForceElementInput {
                        label: "East Heavy Truck".into(),
                        side: "EAST".into(),
                        class_name: "O_Truck_02_covered_F".into(),
                        physics_override: None,
                        start_xy: [1750.0, 512.0],
                        count: 2,
                    }],
                    auto_from_3den: false,
                    objectives: vec![RaceObjectiveInput {
                        id: "mid".into(),
                        name: "Crossroads".into(),
                        xy: [1000.0, 512.0],
                        cap_radius_m: 20.0,
                    }],
                })
                .unwrap(),
            )
            .unwrap();
        assert_eq!(race["rows"][0]["first_to_arrive"], "SIDE_A");

        let clash = rt
            .dispatch_direct(
                "mobility.clash_points",
                json!({
                    "force_a": { "label": "West MRAP", "class_name": "B_MRAP_01_F", "start_xy": [250.0, 512.0] },
                    "force_b": { "label": "East MRAP", "class_name": "B_MRAP_01_F", "start_xy": [1750.0, 512.0] },
                    "tolerance_s": 8.0
                }),
            )
            .unwrap();
        let cp = clash["clash_points"].as_array().unwrap();
        assert!(!cp.is_empty());
        let cx = cp[0]["pos_xy_asl"][0].as_f64().unwrap();
        assert!(
            (cx - 1000.0).abs() < 160.0,
            "equal-speed symmetric forces should clash near x=1000, got x={cx}"
        );

        let _ = RouteMode::Terrain;
    }

    #[test]
    fn loopback_http_mcp_openapi_and_longpoll_events_work_end_to_end() {
        let tmp = TempWorkspaceDir::new();
        let rt = Runtime::new_arc(DbConfig {
            root_dir: tmp.0.clone(),
            max_db_bytes: 16 * 1024 * 1024,
        });

        let port = rt
            .http_server()
            .configure(&rt, true, 0)
            .expect("bind ephemeral port")
            .expect("port active");

        // 1. GET /status
        let status = raw_http_json(port, "GET", "/status", None);
        assert_eq!(status["ok"], true);
        assert_eq!(status["data"]["server_running"], true);
        assert_eq!(status["data"]["port"], port);

        // 2. GET /tools/openai.json & GET /openapi.json
        let openai = raw_http_json(port, "GET", "/tools/openai.json", None);
        assert!(openai["tools"].as_array().unwrap().len() >= 20);
        let openapi = raw_http_json(port, "GET", "/openapi.json", None);
        assert_eq!(openapi["openapi"], "3.1.0");

        // 3. POST /mcp (initialize -> tools/list -> tools/call)
        let mcp_init = raw_http_json(
            port,
            "POST",
            "/mcp",
            Some(&json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "initialize",
                "params": { "protocolVersion": "2025-03-26" }
            })),
        );
        assert_eq!(mcp_init["result"]["protocolVersion"], "2025-03-26");

        let mcp_call = raw_http_json(
            port,
            "POST",
            "/mcp",
            Some(&json!({
                "jsonrpc": "2.0",
                "id": 2,
                "method": "tools/call",
                "params": {
                    "name": "ai_bridge_status",
                    "arguments": {}
                }
            })),
        );
        assert_eq!(mcp_call["result"]["isError"], false);

        // 4. Long-poll GET /events/wait wakes immediately when SQF pushes an AskAiEvent!
        let rt_push = rt.clone();
        let pusher = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(60));
            rt_push.bridge().push_ask_event(AskAiEvent {
                seq: 0,
                tick_time: 12.5,
                world_name: "Altis".into(),
                mission_name: "OpThunder".into(),
                prompt: "Find hull-down overwatch covering Kavala castle".into(),
                preset_kind: "overwatch".into(),
                target_chat: "active".into(),
                cursor: AskAiCursorContext {
                    pos_xy_asl: [3600.0, 13100.0, 42.0],
                    slope_deg: 6.2,
                    surface_type: "#GdtGrassDry".into(),
                    map_open: true,
                },
                hovered_entity: None,
                local_cover_50m: LocalCoverSummary::default(),
                selected_counts: SelectedCounts::default(),
                focus_zone: None,
                active_los_probe: None,
                active_viewshed_probe: None,
            });
        });

        let wait_res = raw_http_json(port, "GET", "/events/wait?after=0&timeout_ms=5000", None);
        pusher.join().unwrap();
        assert_eq!(wait_res["has_new"], true);
        assert_eq!(wait_res["seq"], 1);
        assert_eq!(
            wait_res["events"][0]["prompt"],
            "Find hull-down overwatch covering Kavala castle"
        );

        rt.http_server().stop();
    }

    fn raw_http_json(port: u16, method: &str, path: &str, body: Option<&Value>) -> Value {
        let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
        let body_str = body
            .map(|v| serde_json::to_string(v).unwrap())
            .unwrap_or_default();
        let req = format!(
            "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nAccept: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body_str}",
            body_str.len()
        );
        stream.write_all(req.as_bytes()).unwrap();
        let mut resp = Vec::new();
        stream.read_to_end(&mut resp).unwrap();
        let text = String::from_utf8_lossy(&resp);
        let (_, json_part) = text.split_once("\r\n\r\n").expect("HTTP response body");
        serde_json::from_str(json_part).expect("valid JSON HTTP response")
    }
}
