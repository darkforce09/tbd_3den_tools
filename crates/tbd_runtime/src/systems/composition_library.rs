//! System handling `db.*` composition library CRUD commands against `tbd_storage::CompositionStore`.

use crate::resources::WorldResources;
use crate::systems::{parse_params, to_json_val};
use serde_json::Value;
use tbd_protocol::messages::composition_library::{DbDeleteRequest, DbReadRequest, DbWriteRequest};
use tbd_protocol::{ErrorCode, ProtocolError};

/// Dispatches `db.list`, `db.read`, `db.write`, and `db.delete`.
pub fn dispatch(
    resources: &WorldResources,
    action: &str,
    params: Value,
) -> Result<Value, ProtocolError> {
    match action {
        "list" => to_json_val(resources.composition_store.list()?),
        "read" => {
            let req: DbReadRequest = parse_params("db.read", params)?;
            to_json_val(resources.composition_store.read(&req.path)?)
        }
        "write" => {
            let req: DbWriteRequest = parse_params("db.write", params)?;
            to_json_val(resources.composition_store.write(&req.path, &req.data)?)
        }
        "delete" => {
            let req: DbDeleteRequest = parse_params("db.delete", params)?;
            to_json_val(resources.composition_store.delete(&req.path)?)
        }
        other => Err(ProtocolError::new(
            ErrorCode::UnknownAction,
            format!("unknown db action '{other}'"),
        )),
    }
}
