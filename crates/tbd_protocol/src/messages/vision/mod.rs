//! Payloads for the `vision.*` 3DEN viewport framing and Focus Zone inspection subsystem.

pub mod viewport_capture;

pub use viewport_capture::{
    VisionCaptureInfoRequest, VisionCaptureInfoResponse, VisionScreenshotRequest,
    VisionScreenshotResponse,
};
