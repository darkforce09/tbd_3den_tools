//! System handling `vision.capture_info` and `vision.screenshot`.

use crate::resources::WorldResources;
use crate::systems::png_encoder::{downscale_rgba, encode_base64, encode_rgba_as_png};
use crate::systems::{parse_params, to_json_val};
use serde_json::{Value, json};
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tbd_protocol::messages::vision::{
    VisionCaptureInfoRequest, VisionCaptureInfoResponse, VisionScreenshotRequest,
    VisionScreenshotResponse,
};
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
        "screenshot" => {
            let req: VisionScreenshotRequest = parse_params("vision.screenshot", params)?;
            let (raw_w, raw_h, raw_rgba) = resources
                .window_input
                .capture_rgba()
                .map_err(|e| ProtocolError::new(ErrorCode::InternalError, e))?;
            let max_w = req.max_width.unwrap_or(0);
            let (width, height, rgba) = downscale_rgba(raw_w, raw_h, &raw_rgba, max_w);
            let png_bytes = encode_rgba_as_png(width, height, &rgba);

            let out_path = match req.output_path.as_deref().map(str::trim) {
                Some(p) if !p.is_empty() => PathBuf::from(p),
                _ => {
                    let ts = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .map(|d| d.as_millis())
                        .unwrap_or(0);
                    let inst = resources.bridge_rpc.instance_id();
                    resources
                        .root_dir
                        .join("captures")
                        .join(format!("screenshot_{inst}_{ts}.png"))
                }
            };
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent).map_err(|e| {
                    ProtocolError::new(
                        ErrorCode::InternalError,
                        format!("failed to create capture dir '{}': {e}", parent.display()),
                    )
                })?;
            }
            fs::write(&out_path, &png_bytes).map_err(|e| {
                ProtocolError::new(
                    ErrorCode::InternalError,
                    format!("failed to write screenshot '{}': {e}", out_path.display()),
                )
            })?;

            let image_base64 = if req.include_base64 {
                Some(encode_base64(&png_bytes))
            } else {
                None
            };
            let bytes_len = png_bytes.len();
            let path_str = out_path.display().to_string();
            to_json_val(VisionScreenshotResponse {
                ok: true,
                path: path_str.clone(),
                width,
                height,
                bytes_len,
                mime_type: "image/png".to_string(),
                image_base64,
                message: format!("Captured {width}x{height} PNG ({bytes_len} bytes) to {path_str}"),
            })
        }
        other => Err(ProtocolError::new(
            ErrorCode::UnknownAction,
            format!("unknown vision action '{other}'"),
        )),
    }
}
