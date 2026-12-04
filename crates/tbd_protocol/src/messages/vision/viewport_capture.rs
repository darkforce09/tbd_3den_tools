//! 3DEN viewport camera framing and capture metadata DTOs (`vision.*`).

use crate::messages::editor::{CameraSnapshot, FocusZone};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Request parameters for `vision.capture_info`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct VisionCaptureInfoRequest {
    /// Optional target `[x, y]` to point the 3DEN camera at before returning viewport metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focus_xy: Option<[f64; 2]>,
    /// Camera altitude above ground in meters when `focus_xy` is supplied (default `180.0`).
    #[serde(default = "default_alt")]
    pub alt_agl_m: f64,
}

/// Viewport geometry and capture readiness returned by `vision.capture_info`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct VisionCaptureInfoResponse {
    /// `true` when 3DEN is active and its viewport camera is live.
    pub viewport_ready: bool,
    /// Current 3D camera & 2D map framing after any requested camera move.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub camera: Option<CameraSnapshot>,
    /// Active AI Focus Zone framed in the editor, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focus_zone: Option<FocusZone>,
}

/// Request parameters for `vision.screenshot`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct VisionScreenshotRequest {
    /// Optional output `.png` file path (defaults to `<root_dir>/captures/screenshot_<instance_id>_<ts>.png`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_path: Option<String>,
    /// Optional maximum output width in pixels (`0` or omitted keeps native resolution; e.g. `1280` downscales cleanly).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_width: Option<u32>,
    /// When `true`, also return the encoded PNG as base64 in `image_base64` (and as an MCP image content block).
    #[serde(default)]
    pub include_base64: bool,
}

/// Captured Arma 3 window screenshot returned by `vision.screenshot`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct VisionScreenshotResponse {
    /// `true` when the screenshot was captured and written successfully.
    pub ok: bool,
    /// Saved `.png` file path on disk.
    pub path: String,
    /// Captured image width in pixels.
    pub width: u32,
    /// Captured image height in pixels.
    pub height: u32,
    /// Encoded PNG size in bytes.
    pub bytes_len: usize,
    /// MIME type (`"image/png"`).
    pub mime_type: String,
    /// Optional base64-encoded PNG payload when `include_base64 == true`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_base64: Option<String>,
    /// Diagnostic status message.
    pub message: String,
}

fn default_alt() -> f64 {
    180.0
}
