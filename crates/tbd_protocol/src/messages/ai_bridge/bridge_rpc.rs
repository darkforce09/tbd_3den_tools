//! Main-thread SQF RPC job polling, completion, and live editor context push payloads.

use crate::messages::editor::EditorContextSnapshot;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Main-thread SQF RPC job queued by Rust for execution inside Arma 3.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PendingSqfRpc {
    /// Unique job correlation ID passed back to `ai_bridge.complete`.
    pub request_id: String,
    /// SQF action tag (for example `"scan_tiles"`, `"check_los"`, `"draw_overlay"`).
    pub method: String,
    /// Action-specific JSON parameters.
    #[serde(default)]
    pub params: Value,
}

/// Response payload for `ai_bridge.poll` called by the 3DEN UI/callback dispatcher.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct BridgePollResponse {
    /// Next queued SQF RPC job to execute on the main engine thread, or `None` when idle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub job: Option<PendingSqfRpc>,
}

/// Request parameters for `ai_bridge.complete` delivering an SQF RPC result back to Rust.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct BridgeCompleteRequest {
    /// Correlation ID from [`PendingSqfRpc::request_id`].
    pub request_id: String,
    /// `true` if SQF execution succeeded without throwing an exception.
    pub ok: bool,
    /// Structured JSON result when `ok == true`.
    #[serde(default)]
    pub data: Value,
    /// Diagnostic error string when `ok == false`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Response payload for `ai_bridge.complete`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct BridgeCompleteResponse {
    /// `true` if a waiting caller matched `request_id` and received the result.
    pub accepted: bool,
}

/// Request parameters for `ai_bridge.push_context` updating the cached live 3DEN state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct BridgePushContextRequest {
    /// Latest 3DEN camera, selection, focus zone, and interactive probe snapshot.
    pub context: EditorContextSnapshot,
}

/// Response payload for `ai_bridge.push_context`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct BridgePushContextResponse {
    /// Always `true` once cached.
    pub updated: bool,
}
