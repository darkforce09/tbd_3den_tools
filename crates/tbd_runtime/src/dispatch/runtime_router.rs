//! Static namespace dispatcher and top-level [`Runtime`] façade wrapping `Arc<WorldResources>`.

use crate::dispatch::rv_extension_framing::{
    DispatchOutcome, encode_success, error_outcome, parse_rv_params,
};
use crate::resources::{CallbackBridge, WorldResources};
use crate::systems::{
    agent_sessions, ai_bridge, assets, chunk_transfer, composition_library, core_lifecycle,
    eden_attributes, editor, external_tools, lobby_control, menu_navigation, mobility,
    session_control, settings_control, terrain, ui_automation, vision,
};
use serde_json::Value;
use std::sync::Arc;
use tbd_protocol::wire::subsystem_namespaces::{
    RESERVED_AI_SUBSYSTEMS, SUBSYSTEM_AGENTS, SUBSYSTEM_AI_BRIDGE, SUBSYSTEM_ASSETS,
    SUBSYSTEM_ATTRIBUTES, SUBSYSTEM_CHUNK, SUBSYSTEM_CORE, SUBSYSTEM_DB, SUBSYSTEM_EDITOR,
    SUBSYSTEM_EXT, SUBSYSTEM_LOBBY, SUBSYSTEM_MENU, SUBSYSTEM_MOBILITY, SUBSYSTEM_SESSION,
    SUBSYSTEM_SETTINGS, SUBSYSTEM_TERRAIN, SUBSYSTEM_UI, SUBSYSTEM_VISION,
};
use tbd_protocol::{ErrorCode, ProtocolError, RequestEnvelope};
use tbd_storage::DbConfig;

/// Top-level extension runtime wrapping shared [`WorldResources`] without any `Weak` cycles.
#[derive(Clone)]
pub struct Runtime {
    resources: Arc<WorldResources>,
}

impl Default for Runtime {
    fn default() -> Self {
        Self::new(DbConfig::default())
    }
}

impl Runtime {
    /// Creates a [`Runtime`] with the full AI Bridge, Terrain, Mobility, Sweet Markers, and Agents suite.
    pub fn new(db_config: DbConfig) -> Self {
        Self {
            resources: Arc::new(WorldResources::new(db_config, true)),
        }
    }

    /// Creates a minimal [`Runtime`] with only `core`, `chunk`, and `db` active (for tests).
    pub fn new_db_only(db_config: DbConfig) -> Self {
        Self {
            resources: Arc::new(WorldResources::new(db_config, false)),
        }
    }

    /// Returns the underlying [`Arc<WorldResources>`].
    pub fn resources(&self) -> &Arc<WorldResources> {
        &self.resources
    }

    /// Returns a handle to the asynchronous [`CallbackBridge`].
    pub fn callbacks(&self) -> &CallbackBridge {
        &self.resources.callbacks
    }

    /// Returns the crate semantic version string exposed via `RVExtensionVersion`.
    pub fn version(&self) -> &str {
        &self.resources.extension_version
    }

    /// Dispatches `<subsystem>.<action>` directly and returns the unchunked JSON [`Value`].
    pub fn dispatch_direct(&self, method: &str, params: Value) -> Result<Value, ProtocolError> {
        dispatch_direct(&self.resources, method, params)
    }

    /// Handles single-string `RVExtension(output, output_size, function)` invocations.
    pub fn dispatch_single(&self, raw_input: &str, max_output_bytes: usize) -> DispatchOutcome {
        let trimmed = raw_input.trim();
        if trimmed.is_empty() {
            return error_outcome(
                ErrorCode::EmptyCommand,
                "request string must not be empty",
                None,
            );
        }

        if trimmed == "version" {
            return DispatchOutcome {
                output: self.resources.extension_version.clone(),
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
            Err(err) => error_outcome(
                ErrorCode::InvalidRequest,
                format!("invalid JSON request envelope: {err}"),
                None,
            ),
        }
    }

    /// Handles structured `RVExtensionArgs(output, output_size, function, argv, argc)` calls.
    pub fn dispatch_args(
        &self,
        method: &str,
        raw_args: &[&str],
        max_output_bytes: usize,
    ) -> DispatchOutcome {
        let trimmed_method = method.trim();
        if trimmed_method.is_empty() {
            return error_outcome(ErrorCode::EmptyCommand, "method must not be empty", None);
        }

        if trimmed_method == "chunk.fetch" {
            return chunk_transfer::handle_chunk_fetch(&self.resources, raw_args);
        }

        let params = match parse_rv_params(raw_args) {
            Ok(val) => val,
            Err(err) => return error_outcome(err.code, err.message, None),
        };

        self.dispatch_method(trimmed_method, params, None, max_output_bytes)
    }

    fn dispatch_method(
        &self,
        method: &str,
        params: Value,
        request_id: Option<String>,
        max_output_bytes: usize,
    ) -> DispatchOutcome {
        match dispatch_direct(&self.resources, method, params) {
            Ok(data) => encode_success(&self.resources.chunks, data, request_id, max_output_bytes),
            Err(err) => error_outcome(err.code, err.message, request_id),
        }
    }
}

/// Statically routes `<subsystem>.<action>` directly to the owning system module.
pub fn dispatch_direct(
    resources: &Arc<WorldResources>,
    method: &str,
    params: Value,
) -> Result<Value, ProtocolError> {
    let Some((namespace, action)) = method.trim().split_once('.') else {
        return Err(ProtocolError::new(
            ErrorCode::InvalidRequest,
            format!("method '{method}' must follow '<subsystem>.<action>' format"),
        ));
    };

    match namespace {
        SUBSYSTEM_CORE => core_lifecycle::dispatch(resources, action),
        SUBSYSTEM_CHUNK => Err(ProtocolError::new(
            ErrorCode::UnknownAction,
            format!("unsupported chunk action '{action}' (use 'chunk.fetch' via RVExtensionArgs)"),
        )),
        SUBSYSTEM_DB => composition_library::dispatch(resources, action, params),
        SUBSYSTEM_AI_BRIDGE if resources.ai_suite_enabled => {
            ai_bridge::dispatch(resources, action, params)
        }
        SUBSYSTEM_TERRAIN if resources.ai_suite_enabled => {
            terrain::dispatch(resources, action, params)
        }
        SUBSYSTEM_MOBILITY if resources.ai_suite_enabled => {
            mobility::dispatch(resources, action, params)
        }
        SUBSYSTEM_EDITOR if resources.ai_suite_enabled => {
            editor::dispatch(resources, action, params)
        }
        SUBSYSTEM_ASSETS if resources.ai_suite_enabled => {
            assets::dispatch(resources, action, params)
        }
        SUBSYSTEM_VISION if resources.ai_suite_enabled => {
            vision::dispatch(resources, action, params)
        }
        SUBSYSTEM_SESSION if resources.ai_suite_enabled => {
            session_control::dispatch(resources, action, params)
        }
        SUBSYSTEM_UI if resources.ai_suite_enabled => {
            ui_automation::dispatch(resources, action, params)
        }
        SUBSYSTEM_LOBBY if resources.ai_suite_enabled => {
            lobby_control::dispatch(resources, action, params)
        }
        SUBSYSTEM_MENU if resources.ai_suite_enabled => {
            menu_navigation::dispatch(resources, action, params)
        }
        SUBSYSTEM_SETTINGS if resources.ai_suite_enabled => {
            settings_control::dispatch(resources, action, params)
        }
        SUBSYSTEM_ATTRIBUTES if resources.ai_suite_enabled => {
            eden_attributes::dispatch(resources, action, params)
        }
        SUBSYSTEM_AGENTS if resources.ai_suite_enabled => {
            agent_sessions::dispatch(resources, action, params)
        }
        SUBSYSTEM_EXT if resources.ai_suite_enabled => {
            external_tools::dispatch(resources, action, params)
        }
        other if RESERVED_AI_SUBSYSTEMS.contains(&other) => Err(ProtocolError::new(
            ErrorCode::SubsystemUnavailable,
            format!("subsystem '{other}' is not registered in this session"),
        )),
        other => Err(ProtocolError::new(
            ErrorCode::UnknownSubsystem,
            format!("unknown subsystem '{other}'"),
        )),
    }
}
