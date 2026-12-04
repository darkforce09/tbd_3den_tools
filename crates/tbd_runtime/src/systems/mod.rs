//! Free-function ECS systems dispatched statically by [`crate::dispatch::runtime_router`].

pub mod agent_sessions;
pub mod ai_bridge;
pub mod assets;
pub mod chunk_transfer;
pub mod composition_library;
pub mod core_lifecycle;
pub mod eden_attributes;
pub mod editor;
pub mod editor_reflection;
pub mod external_tools;
pub mod lobby_control;
pub mod menu_navigation;
pub mod mobility;
pub mod png_encoder;
pub mod rpt_log_reader;
pub(crate) mod screen_support;
pub mod session_control;
pub mod settings_control;
pub mod terrain;
pub mod ui_automation;
pub(crate) mod value_validation;
pub mod vision;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use tbd_protocol::{ErrorCode, ProtocolError};

/// Deserializes request parameters for `method`, normalizing JSON `null` to `{}`.
pub(crate) fn parse_params<T: DeserializeOwned>(
    method: &str,
    params: Value,
) -> Result<T, ProtocolError> {
    let normalized = if params.is_null() { json!({}) } else { params };
    serde_json::from_value(normalized).map_err(|e| {
        ProtocolError::new(ErrorCode::InvalidArguments, format!("{method} params: {e}"))
    })
}

/// Serializes a typed response into a JSON [`Value`].
pub(crate) fn to_json_val<T: Serialize>(val: T) -> Result<Value, ProtocolError> {
    serde_json::to_value(val)
        .map_err(|e| ProtocolError::new(ErrorCode::InternalError, e.to_string()))
}
