//! System handling `vision.capture_info` camera framing and visual capture metadata.

use crate::resources::WorldResources;
use crate::systems::{parse_params, to_json_val};
use serde_json::{Value, json};
use std::time::Duration;
use tbd_protocol::messages::vision::{VisionCaptureInfoRequest, VisionCaptureInfoResponse};
use tbd_protocol::{ErrorCode, ProtocolError};

/// Dispatches `vision.*` requests.
pub fn dispatch(
    resources: &WorldResources,
    action: &str,
    params: Value,
) -> Result<Value, ProtocolError> {
    match action {
        "capture_info" => {
            let req: VisionCaptureInfoRequest = parse_params("vision.capture_info", params)?;
            if let Some(xy) = req.focus_xy
                && resources.bridge_rpc.is_eden_live()
            {
                let _ = resources.bridge_rpc.call_sqf(
                    "focus_camera",
                    json!({ "xy": xy, "alt_agl_m": req.alt_agl_m }),
                    Duration::from_secs(5),
                );
            }
            let ctx = resources.bridge_rpc.latest_context();
            to_json_val(VisionCaptureInfoResponse {
                viewport_ready: resources.bridge_rpc.is_eden_live(),
                camera: ctx.as_ref().map(|c| c.camera.clone()),
                focus_zone: ctx.and_then(|c| c.effective_zone),
            })
        }
        other => Err(ProtocolError::new(
            ErrorCode::UnknownAction,
            format!("unknown vision action '{other}'"),
        )),
    }
}
