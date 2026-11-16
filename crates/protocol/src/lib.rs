//! Wire protocol envelopes, UTF-8 chunking, `RVExtensionArgs` unquoting,
//! JSON Schema generation, universal AI tool catalogs, and subsystem extension traits
//! for TBD 3den Tools.

#![deny(missing_docs)]

pub mod chunking;
pub mod envelope;
pub mod rv_args;
pub mod schema;
pub mod subsystems;
pub mod tools_catalog;

pub use chunking::{compute_utf8_chunks, truncate_utf8_prefix, DEFAULT_CHUNK_BYTE_LIMIT};
pub use envelope::{
    CallbackEnvelope, ChunkFetchRequest, CorePingResponse, ErrorCode, ErrorPayload,
    RequestEnvelope, ResponseEnvelope, ResponseStatus, TransferDescriptor, PROTOCOL_VERSION,
};
pub use rv_args::unquote_rv_arg;
pub use schema::{
    generate_ai_tools_schema_json, generate_protocol_schema_json, IpcProtocolSchemaCatalog,
};
pub use subsystems::{ProtocolError, SubsystemHandler};
pub use tools_catalog::{
    build_ai_tools_catalog, build_mcp_tools_json, build_openai_tools_json, build_openapi_spec_json,
    resolve_tool_or_method, AiToolDescriptor, EmptyToolParams,
};
