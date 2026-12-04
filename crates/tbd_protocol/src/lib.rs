//! Pure wire envelopes, UTF-8 chunking, `RVExtensionArgs` unquoting, JSON Schemas,
//! universal AI tool catalogs, and passive message DTOs for TBD 3den Tools.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod catalog;
pub mod error;
pub mod messages;
pub mod wire;

#[cfg(test)]
mod tests;

pub use catalog::{
    AiToolDescriptor, EmptyToolParams, IpcProtocolSchemaCatalog, build_ai_tools_catalog,
    build_full_catalog, build_mcp_tools_json, build_openai_tools_json, build_openapi_spec_json,
    external_tool_descriptors, generate_ai_tools_schema_json, generate_protocol_schema_json,
    resolve_tool_or_method,
};
pub use error::ProtocolError;
pub use wire::{
    CallbackEnvelope, ChunkFetchRequest, CorePingResponse, DEFAULT_CHUNK_BYTE_LIMIT, ErrorCode,
    ErrorPayload, PROTOCOL_VERSION, RequestEnvelope, ResponseEnvelope, ResponseStatus,
    TransferDescriptor, compute_utf8_chunks, truncate_utf8_prefix, unquote_rv_arg,
};
