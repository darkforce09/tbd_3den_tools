//! Request router connecting `core.*`, `chunk.*`, `db.*`, and pluggable Step 2 subsystems.

use crate::callback::CallbackBridge;
use crate::chunk_store::ChunkStore;
use crate::db::{DbConfig, DbManager};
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

/// Central extension runtime holding subsystems, chunk transfer cache, and engine callback bridge.
pub struct Runtime {
    extension_version: String,
    db: Arc<DbManager>,
    chunks: ChunkStore,
    callbacks: CallbackBridge,
    subsystems: RwLock<HashMap<&'static str, Arc<dyn SubsystemHandler>>>,
}

impl Default for Runtime {
    fn default() -> Self {
        Self::new(DbConfig::default())
    }
}

impl Runtime {
    /// Creates a new [`Runtime`] with the built-in `db` subsystem registered.
    pub fn new(db_config: DbConfig) -> Self {
        let db = Arc::new(DbManager::new(db_config));
        let mut map: HashMap<&'static str, Arc<dyn SubsystemHandler>> = HashMap::new();
        map.insert(SUBSYSTEM_DB, db.clone());

        Self {
            extension_version: env!("CARGO_PKG_VERSION").to_string(),
            db,
            chunks: ChunkStore::new(),
            callbacks: CallbackBridge::new(),
            subsystems: RwLock::new(map),
        }
    }

    /// Registers an additional [`SubsystemHandler`] (such as `editor`, `terrain`, `mobility`,
    /// `assets`, or `vision`).
    pub fn register_subsystem(&self, handler: Arc<dyn SubsystemHandler>) {
        self.subsystems.write().insert(handler.namespace(), handler);
    }

    /// Returns a handle to the asynchronous [`CallbackBridge`].
    pub fn callbacks(&self) -> &CallbackBridge {
        &self.callbacks
    }

    /// Returns the crate version string exposed via `RVExtensionVersion`.
    pub fn version(&self) -> &str {
        &self.extension_version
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
        let Some((namespace, action)) = method.split_once('.') else {
            return self.error_outcome(
                ErrorCode::InvalidRequest,
                format!("method '{method}' must follow '<subsystem>.<action>' format"),
                request_id,
            );
        };

        let result = match namespace {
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
        };

        match result {
            Ok(data) => self.encode_success(data, request_id, max_output_bytes),
            Err(err) => self.error_outcome(err.code, err.message, request_id),
        }
    }

    fn handle_core(&self, action: &str) -> Result<Value, ProtocolError> {
        match action {
            "ping" | "version" => {
                let schema_version = self.db.schema_version()?;
                let mut subsystems: Vec<String> =
                    vec![SUBSYSTEM_CORE.to_string(), SUBSYSTEM_CHUNK.to_string()];
                subsystems.extend(self.subsystems.read().keys().map(|k| (*k).to_string()));
                subsystems.sort();
                subsystems.dedup();

                let resp = CorePingResponse {
                    extension_version: self.extension_version.clone(),
                    protocol_version: PROTOCOL_VERSION,
                    database_schema_version: schema_version,
                    subsystems,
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
        // Reserve 1 byte for NUL terminator and clamp to DEFAULT_CHUNK_BYTE_LIMIT.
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
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};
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

        // Simulate Arma 3's RVExtensionArgs outer-quote + doubled-inner-quote escaping!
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

        // Read back: response exceeds 8192 bytes, so router stages it as chunks.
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
        let runtime = Runtime::new(DbConfig {
            root_dir: tmp.0.clone(),
            max_db_bytes: 1024 * 1024,
        });

        for ns in ["editor", "terrain", "mobility", "assets", "vision"] {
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
}
