//! Scalability boundary payloads for the `vision.*` 3DEN viewport and Focus Zone
//! visual inspection subsystem.

use crate::subsystems::editor::{CameraSnapshot, FocusZone};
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

fn default_alt() -> f64 {
    180.0
}
