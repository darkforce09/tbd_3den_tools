//! Per-instance Arma 3 `.rpt` log reading DTOs (`session.read_rpt`).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Request parameters for `session.read_rpt`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ReadRptRequest {
    /// Optional byte offset to read incrementally from (use `next_offset` from a previous call).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since_offset: Option<u64>,
    /// Maximum trailing lines to return when `since_offset` is omitted (default `200`, max `2000`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tail_lines: Option<usize>,
    /// Optional case-sensitive substring filter (for example `"[OFCRA]"`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contains: Option<String>,
    /// When `true`, return only lines matching Arma 3 script errors or `[ERROR]` markers.
    #[serde(default)]
    pub errors_only: bool,
}

/// Response payload for `session.read_rpt`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ReadRptResponse {
    /// Filesystem path of the matched `.rpt` log file for this Arma 3 instance.
    pub rpt_path: String,
    /// Total file size in bytes at the time of the read.
    pub file_size: u64,
    /// Byte offset at the end of the read, suitable for passing as `since_offset` on the next poll.
    pub next_offset: u64,
    /// Number of lines in `lines`.
    pub total_matched_lines: usize,
    /// Matched `.rpt` log lines (stripped of trailing CR/LF).
    pub lines: Vec<String>,
    /// Script-error lines detected within the scanned window (`Error in expression`, `Error `, `[ERROR]`).
    pub script_errors: Vec<String>,
}
