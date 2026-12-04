//! System handling `core.ping` and `core.version`.

use crate::resources::WorldResources;
use crate::systems::to_json_val;
use serde_json::Value;
use tbd_protocol::{CorePingResponse, ErrorCode, PROTOCOL_VERSION, ProtocolError};

/// Dispatches `core.*` lifecycle requests.
pub fn dispatch(resources: &WorldResources, action: &str) -> Result<Value, ProtocolError> {
    match action {
        "ping" | "version" => {
            let schema_version = resources.composition_store.schema_version()?;
            let resp = CorePingResponse {
                extension_version: resources.extension_version.clone(),
                protocol_version: PROTOCOL_VERSION,
                database_schema_version: schema_version,
                subsystems: resources.registered_subsystems(),
            };
            to_json_val(resp)
        }
        other => Err(ProtocolError::new(
            ErrorCode::UnknownAction,
            format!("unknown core action '{other}'"),
        )),
    }
}
