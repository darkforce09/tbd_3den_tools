//! Wire framing, versioned JSON envelopes, UTF-8 chunking, `RVExtensionArgs` unquoting,
//! and subsystem namespace constants.

pub mod rpc_envelope;
pub mod rv_arg_unquoting;
pub mod subsystem_namespaces;
pub mod utf8_chunking;

pub use rpc_envelope::{
    CallbackEnvelope, ChunkFetchRequest, CorePingResponse, ErrorCode, ErrorPayload,
    PROTOCOL_VERSION, RequestEnvelope, ResponseEnvelope, ResponseStatus, TransferDescriptor,
};
pub use rv_arg_unquoting::unquote_rv_arg;
pub use subsystem_namespaces::{
    RESERVED_AI_SUBSYSTEMS, SUBSYSTEM_AGENTS, SUBSYSTEM_AI_BRIDGE, SUBSYSTEM_ASSETS,
    SUBSYSTEM_CHUNK, SUBSYSTEM_CORE, SUBSYSTEM_DB, SUBSYSTEM_EDITOR, SUBSYSTEM_MOBILITY,
    SUBSYSTEM_SESSION, SUBSYSTEM_TERRAIN, SUBSYSTEM_VISION,
};
pub use utf8_chunking::{DEFAULT_CHUNK_BYTE_LIMIT, compute_utf8_chunks, truncate_utf8_prefix};
