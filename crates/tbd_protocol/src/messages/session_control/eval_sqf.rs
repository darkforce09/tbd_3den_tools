//! SQF execution request and response DTOs (`session.eval_sqf`).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Execution scope mirroring Arma 3 Debug Console buttons (`LOCAL EXEC`, `SERVER EXEC`, `GLOBAL EXEC`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum EvalSqfTarget {
    /// Execute locally on the targeted Arma 3 instance (`call compile code`) and return the value.
    #[default]
    Local,
    /// Execute on the server (locally when `isServer`, or via `remoteExecCall` to server target `2`).
    Server,
    /// Execute globally on every connected machine (`remoteExecCall` target `0`).
    Global,
}

/// Request parameters for `session.eval_sqf`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct EvalSqfRequest {
    /// SQF code string to compile and execute.
    pub code: String,
    /// Execution target (`"local"`, `"server"`, or `"global"`; default `"local"`).
    #[serde(default)]
    pub target: EvalSqfTarget,
    /// Maximum milliseconds to wait for the SQF main thread to complete (`500..=30000`, default `10000`).
    #[serde(default = "default_eval_timeout_ms")]
    pub timeout_ms: u64,
}

/// Response payload for `session.eval_sqf`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct EvalSqfResponse {
    /// `true` when SQF compilation and execution succeeded without throwing an exception.
    pub ok: bool,
    /// Effective target scope that was executed.
    pub target: EvalSqfTarget,
    /// `true` when execution was dispatched asynchronously via `remoteExecCall`.
    #[serde(default)]
    pub remote_dispatched: bool,
    /// `true` when the evaluated expression produced a non-`nil` return value.
    #[serde(default)]
    pub has_value: bool,
    /// Structured JSON representation of the return value (or `null` when `nil` / remote-dispatched).
    #[serde(default)]
    pub value: Value,
    /// SQF `str` representation of the return value (or `"<nil>"`).
    #[serde(default)]
    pub value_str: String,
    /// SQF `typeName` of the return value (or `"NOTHING"`).
    #[serde(default)]
    pub value_type: String,
    /// Exception or rejection message when `ok == false`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

fn default_eval_timeout_ms() -> u64 {
    10_000
}
