//! Versioned JSON envelopes for synchronous `callExtension` RPC and
//! asynchronous `ExtensionCallback` push events.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Wire protocol version implemented by this crate.
pub const PROTOCOL_VERSION: u32 = 1;

/// Machine-readable error categories returned in [`ErrorPayload`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    /// No method name was provided.
    EmptyCommand,
    /// Request JSON or envelope structure could not be parsed.
    InvalidRequest,
    /// Method namespace does not match any known subsystem.
    UnknownSubsystem,
    /// Subsystem namespace is reserved but not active in the current runtime mode.
    SubsystemUnavailable,
    /// Action name within a valid subsystem namespace is unknown.
    UnknownAction,
    /// Request parameters failed validation or deserialization.
    InvalidArguments,
    /// Storage path is empty, too long, or invalid.
    InvalidPath,
    /// Requested item does not exist.
    NotFound,
    /// Operation would exceed the configured storage size limit.
    QuotaExceeded,
    /// Chunk transfer session ID does not exist or has expired.
    TransferNotFound,
    /// Chunk index is out of bounds for the transfer session.
    ChunkOutOfRange,
    /// Underlying SQLite operation failed.
    DatabaseError,
    /// Unexpected internal failure or caught FFI panic.
    InternalError,
}

/// Structured error details inside a failed [`ResponseEnvelope`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ErrorPayload {
    /// Machine-readable error category.
    pub code: ErrorCode,
    /// Human-readable diagnostic message.
    pub message: String,
}

/// Metadata describing a multi-chunk response staged in the router cache.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TransferDescriptor {
    /// Unique identifier passed to `chunk.fetch` to read each chunk.
    pub transfer_id: String,
    /// Total UTF-8 byte length of the staged JSON `data` payload.
    pub total_bytes: usize,
    /// Total number of chunks (`0..chunk_count`) to fetch sequentially.
    pub chunk_count: usize,
}

/// Inbound RPC envelope when invoking the extension via single-string JSON mode.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct RequestEnvelope {
    /// Fully qualified `<subsystem>.<action>` method name (for example `"db.read"`).
    pub method: String,
    /// Method-specific JSON parameters object or value.
    #[serde(default)]
    pub params: Value,
    /// Optional caller correlation ID echoed in [`ResponseEnvelope`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
}

/// Discriminator describing how a [`ResponseEnvelope`] carries its result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ResponseStatus {
    /// Result is inline in [`ResponseEnvelope::data`].
    Ok,
    /// Result exceeded the single-call buffer limit and was staged as chunks in [`ResponseEnvelope::transfer`].
    Chunked,
    /// Call failed; details are in [`ResponseEnvelope::error`].
    Error,
}

/// Outbound RPC envelope returned from `RVExtension` / `RVExtensionArgs`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ResponseEnvelope {
    /// Wire protocol version (`1`).
    pub protocol_version: u32,
    /// `true` for [`ResponseStatus::Ok`] and [`ResponseStatus::Chunked`], `false` for [`ResponseStatus::Error`].
    pub ok: bool,
    /// Delivery status of the response.
    pub status: ResponseStatus,
    /// Optional caller correlation ID echoed from the request.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Inline method result when `status` is [`ResponseStatus::Ok`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
    /// Staged transfer descriptor when `status` is [`ResponseStatus::Chunked`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transfer: Option<TransferDescriptor>,
    /// Error details when `status` is [`ResponseStatus::Error`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<ErrorPayload>,
}

impl ResponseEnvelope {
    /// Builds an inline success envelope carrying `data`.
    pub fn ok(data: Value, request_id: Option<String>) -> Self {
        Self {
            protocol_version: PROTOCOL_VERSION,
            ok: true,
            status: ResponseStatus::Ok,
            request_id,
            data: Some(data),
            transfer: None,
            error: None,
        }
    }

    /// Builds a chunked transfer header envelope describing a staged payload.
    pub fn chunked(transfer: TransferDescriptor, request_id: Option<String>) -> Self {
        Self {
            protocol_version: PROTOCOL_VERSION,
            ok: true,
            status: ResponseStatus::Chunked,
            request_id,
            data: None,
            transfer: Some(transfer),
            error: None,
        }
    }

    /// Builds a structured error envelope.
    pub fn err(code: ErrorCode, message: impl Into<String>, request_id: Option<String>) -> Self {
        Self {
            protocol_version: PROTOCOL_VERSION,
            ok: false,
            status: ResponseStatus::Error,
            request_id,
            data: None,
            transfer: None,
            error: Some(ErrorPayload {
                code,
                message: message.into(),
            }),
        }
    }
}

/// Asynchronous event payload pushed from Rust into Arma 3 via `RVExtensionRegisterCallback`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct CallbackEnvelope {
    /// Wire protocol version (`1`).
    pub protocol_version: u32,
    /// Event topic or RPC command name (`"ai_bridge.rpc"`, `"agents.event"`, `"core.ready"`, etc.).
    pub event: String,
    /// Optional request correlation ID when Arma must reply to an async RPC.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Event-specific JSON payload.
    pub data: Value,
}

impl CallbackEnvelope {
    /// Creates a versioned callback payload ready to serialize for `ExtensionCallback`.
    pub fn new(event: impl Into<String>, data: Value, request_id: Option<String>) -> Self {
        Self {
            protocol_version: PROTOCOL_VERSION,
            event: event.into(),
            request_id,
            data,
        }
    }
}

/// Response payload for `core.ping` and `core.version`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CorePingResponse {
    /// Semantic version of the Rust extension crate.
    pub extension_version: String,
    /// Wire protocol version supported by the extension.
    pub protocol_version: u32,
    /// Active SQLite `PRAGMA user_version` schema revision.
    pub database_schema_version: i32,
    /// Sorted list of active subsystem namespaces registered in the router.
    pub subsystems: Vec<String>,
}

/// Request parameters for `chunk.fetch`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ChunkFetchRequest {
    /// Transfer identifier returned in [`TransferDescriptor::transfer_id`].
    pub transfer_id: String,
    /// Zero-based chunk index (`0..chunk_count`).
    pub index: usize,
}
