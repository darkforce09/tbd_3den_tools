//! Arma 3 `RVExtension` / `RVExtensionArgs` parameter unquoting, response framing,
//! and UTF-8 chunk fallback helpers.

use crate::resources::ChunkTransferStore;
use serde_json::{Value, json};
use tbd_protocol::{
    ChunkFetchRequest, DEFAULT_CHUNK_BYTE_LIMIT, ErrorCode, ProtocolError, ResponseEnvelope,
    unquote_rv_arg,
};

/// Result produced by [`crate::Runtime::dispatch_args`] and [`crate::Runtime::dispatch_single`].
#[derive(Debug, Clone)]
pub struct DispatchOutcome {
    /// Serialized payload to copy into Arma 3's C `output` buffer.
    pub output: String,
    /// Return code surfaced as `_ret select 1` by `RVExtensionArgs` (`0` = success, `1` = error).
    pub return_code: i32,
}

/// Parses argument 0 of `RVExtensionArgs` into a JSON [`Value`], unquoting Arma 3 doubled quotes.
pub fn parse_rv_params(raw_args: &[&str]) -> Result<Value, ProtocolError> {
    if raw_args.is_empty() {
        return Ok(json!({}));
    }
    let unquoted = unquote_rv_arg(raw_args[0]);
    let trimmed = unquoted.trim();
    if trimmed.is_empty() {
        return Ok(json!({}));
    }
    serde_json::from_str::<Value>(trimmed).map_err(|e| {
        ProtocolError::new(
            ErrorCode::InvalidRequest,
            format!("argument 0 must be valid JSON: {e}"),
        )
    })
}

/// Parses `chunk.fetch` arguments either as `[transfer_id, index]` or a JSON object.
pub fn parse_chunk_fetch_args(raw_args: &[&str]) -> Result<ChunkFetchRequest, ProtocolError> {
    if raw_args.len() >= 2 {
        let transfer_id = unquote_rv_arg(raw_args[0]).into_owned();
        let index_str = unquote_rv_arg(raw_args[1]);
        let index = index_str.trim().parse::<usize>().map_err(|e| {
            ProtocolError::new(
                ErrorCode::InvalidArguments,
                format!("invalid chunk index: {e}"),
            )
        })?;
        Ok(ChunkFetchRequest { transfer_id, index })
    } else if raw_args.len() == 1 {
        let unquoted = unquote_rv_arg(raw_args[0]);
        serde_json::from_str::<ChunkFetchRequest>(&unquoted).map_err(|e| {
            ProtocolError::new(
                ErrorCode::InvalidArguments,
                format!("invalid chunk.fetch JSON: {e}"),
            )
        })
    } else {
        Err(ProtocolError::new(
            ErrorCode::InvalidArguments,
            "chunk.fetch requires [transfer_id, index] or a JSON object",
        ))
    }
}

/// Encodes a successful JSON `data` payload inline when it fits in `max_output_bytes`,
/// or stages it into `chunks` and emits a [`ResponseEnvelope::chunked`] header.
pub fn encode_success(
    chunks: &ChunkTransferStore,
    data: Value,
    request_id: Option<String>,
    max_output_bytes: usize,
) -> DispatchOutcome {
    let safe_budget = max_output_bytes
        .saturating_sub(1)
        .clamp(256, DEFAULT_CHUNK_BYTE_LIMIT);

    let inline_env = ResponseEnvelope::ok(data.clone(), request_id.clone());
    let inline_json = match serde_json::to_string(&inline_env) {
        Ok(s) => s,
        Err(e) => {
            return error_outcome(
                ErrorCode::InternalError,
                format!("response serialization failed: {e}"),
                request_id,
            );
        }
    };

    if inline_json.len() <= safe_budget {
        return DispatchOutcome {
            output: inline_json,
            return_code: 0,
        };
    }

    let data_json = match serde_json::to_string(&data) {
        Ok(s) => s,
        Err(e) => {
            return error_outcome(
                ErrorCode::InternalError,
                format!("chunk payload serialization failed: {e}"),
                request_id,
            );
        }
    };

    let descriptor = chunks.stage(data_json, safe_budget);
    let chunked_env = ResponseEnvelope::chunked(descriptor, request_id);
    let output = serde_json::to_string(&chunked_env).unwrap_or_else(|_| {
        r#"{"protocol_version":1,"ok":false,"status":"error","error":{"code":"internal_error","message":"chunk header serialization failed"}}"#.to_string()
    });
    DispatchOutcome {
        output,
        return_code: 0,
    }
}

/// Encodes a structured protocol error with `return_code = 1`.
pub fn error_outcome(
    code: ErrorCode,
    message: impl Into<String>,
    request_id: Option<String>,
) -> DispatchOutcome {
    let env = ResponseEnvelope::err(code, message, request_id);
    let output = serde_json::to_string(&env).unwrap_or_else(|_| {
        r#"{"protocol_version":1,"ok":false,"status":"error","error":{"code":"internal_error","message":"error serialization failed"}}"#.to_string()
    });
    DispatchOutcome {
        output,
        return_code: 1,
    }
}
