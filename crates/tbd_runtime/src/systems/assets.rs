//! System handling `assets.search` and `assets.vehicle_spec` queries.

use crate::resources::WorldResources;
use crate::systems::mobility::resolve_vehicle_spec;
use crate::systems::{parse_params, to_json_val};
use serde_json::Value;
use std::time::Duration;
use tbd_protocol::messages::assets::{
    AssetsSearchRequest, AssetsSearchResponse, VehicleSpecRequest, VehicleSpecResponse,
};
use tbd_protocol::{ErrorCode, ProtocolError};

/// Dispatches `assets.*` requests.
pub fn dispatch(
    resources: &WorldResources,
    action: &str,
    params: Value,
) -> Result<Value, ProtocolError> {
    match action {
        "search" => {
            let req: AssetsSearchRequest = parse_params("assets.search", params)?;
            let val = resources.bridge_rpc.call_sqf(
                "search_assets",
                to_json_val(&req)?,
                Duration::from_secs(12),
            )?;
            let parsed: AssetsSearchResponse = serde_json::from_value(val)
                .map_err(|e| ProtocolError::new(ErrorCode::InternalError, e.to_string()))?;
            to_json_val(parsed)
        }
        "vehicle_spec" => {
            let req: VehicleSpecRequest = parse_params("assets.vehicle_spec", params)?;
            let spec = resolve_vehicle_spec(resources, &req.class_name, None);
            to_json_val(VehicleSpecResponse { spec })
        }
        other => Err(ProtocolError::new(
            ErrorCode::UnknownAction,
            format!("unknown assets action '{other}'"),
        )),
    }
}
