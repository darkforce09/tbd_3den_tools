//! Wire protocol envelopes, UTF-8 chunking, `RVExtensionArgs` unquoting,
//! JSON Schema generation, and subsystem extension traits for TBD 3den Tools.

#![deny(missing_docs)]

pub mod chunking;
pub mod envelope;
pub mod rv_args;
pub mod schema;
pub mod subsystems;

pub use chunking::{compute_utf8_chunks, truncate_utf8_prefix, DEFAULT_CHUNK_BYTE_LIMIT};
pub use envelope::{
    CallbackEnvelope, ChunkFetchRequest, CorePingResponse, ErrorCode, ErrorPayload,
    RequestEnvelope, ResponseEnvelope, ResponseStatus, TransferDescriptor, PROTOCOL_VERSION,
};
pub use rv_args::unquote_rv_arg;
pub use schema::{generate_protocol_schema_json, IpcProtocolSchemaCatalog};
pub use subsystems::{ProtocolError, SubsystemHandler};
