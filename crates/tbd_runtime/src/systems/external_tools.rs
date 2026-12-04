//! System dispatching `ext.<name>` external mod AI tools to their SQF handlers.

use crate::resources::WorldResources;
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;
use tbd_protocol::{ErrorCode, ProtocolError};

/// Runs the registered SQF handler of external tool `name` with `params` as its arguments.
pub fn dispatch(
    resources: &Arc<WorldResources>,
    name: &str,
    params: Value,
) -> Result<Value, ProtocolError> {
    let Some(tool) = resources.external_tools.get(name) else {
        return Err(ProtocolError::new(
            ErrorCode::UnknownAction,
            format!("external tool '{name}' is not registered"),
        ));
    };
    let args = if params.is_null() { json!({}) } else { params };
    resources.bridge_rpc.call_sqf(
        "invoke_external_tool",
        json!({ "tool": tool.name, "args": args }),
        Duration::from_secs(u64::from(tool.timeout_s)),
    )
}
