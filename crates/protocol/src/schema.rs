//! Canonical JSON Schema bundle generation and CI drift verification.

use crate::envelope::{
    CallbackEnvelope, ChunkFetchRequest, CorePingResponse, RequestEnvelope, ResponseEnvelope,
};
use crate::subsystems::db::{
    DbDeleteRequest, DbDeleteResponse, DbListResponse, DbReadRequest, DbReadResponse,
    DbWriteRequest, DbWriteResponse,
};
use schemars::{schema_for, JsonSchema};
use serde::{Deserialize, Serialize};

/// Aggregated catalog of all IPC protocol envelopes and subsystem payloads so
/// `schemars` emits one self-contained JSON Schema document.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct IpcProtocolSchemaCatalog {
    /// Inbound single-string JSON request envelope.
    pub request_envelope: RequestEnvelope,
    /// Outbound synchronous response envelope.
    pub response_envelope: ResponseEnvelope,
    /// Asynchronous `ExtensionCallback` push envelope.
    pub callback_envelope: CallbackEnvelope,
    /// `core.ping` / `core.version` response payload.
    pub core_ping_response: CorePingResponse,
    /// `chunk.fetch` request parameters.
    pub chunk_fetch_request: ChunkFetchRequest,
    /// `db.list` response payload.
    pub db_list_response: DbListResponse,
    /// `db.read` request parameters.
    pub db_read_request: DbReadRequest,
    /// `db.read` response payload.
    pub db_read_response: DbReadResponse,
    /// `db.write` request parameters.
    pub db_write_request: DbWriteRequest,
    /// `db.write` response payload.
    pub db_write_response: DbWriteResponse,
    /// `db.delete` request parameters.
    pub db_delete_request: DbDeleteRequest,
    /// `db.delete` response payload.
    pub db_delete_response: DbDeleteResponse,
}

/// Renders the canonical pretty-printed JSON Schema for the IPC protocol.
pub fn generate_protocol_schema_json() -> String {
    let root = schema_for!(IpcProtocolSchemaCatalog);
    let mut json =
        serde_json::to_string_pretty(&root).expect("protocol JSON Schema must serialize");
    json.push('\n');
    json
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn committed_schema_matches_protocol_types() {
        let schema_path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../schemas/ipc_protocol.schema.json");
        let expected = generate_protocol_schema_json();
        if std::env::var_os("UPDATE_SCHEMA").is_some() {
            if let Some(parent) = schema_path.parent() {
                std::fs::create_dir_all(parent).expect("create schemas directory");
            }
            std::fs::write(&schema_path, &expected).expect("write committed schema file");
        }
        let committed = std::fs::read_to_string(&schema_path).unwrap_or_else(|err| {
            panic!(
                "failed to read committed schema at {} (set UPDATE_SCHEMA=1 to regenerate): {}",
                schema_path.display(),
                err
            )
        });
        assert_eq!(
            committed, expected,
            "schemas/ipc_protocol.schema.json is out of sync with crates/protocol types (set UPDATE_SCHEMA=1 to regenerate)"
        );
    }
}
