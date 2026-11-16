//! Request and response payloads for the `db.*` composition library subsystem.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Response payload for `db.list`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DbListResponse {
    /// Normalized `/` composition and folder placeholder paths stored in the library.
    pub paths: Vec<String>,
}

/// Request parameters for `db.read`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DbReadRequest {
    /// Composition path to read (for example `"Bases/FOB_Alpha"`).
    pub path: String,
}

/// Response payload for `db.read`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DbReadResponse {
    /// Normalized composition path.
    pub path: String,
    /// Stored UTF-8 composition payload.
    pub data: String,
    /// Stored payload size in bytes.
    pub size: usize,
    /// Unix timestamp (seconds) when the entry was last written, if recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<i64>,
}

/// Request parameters for `db.write`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DbWriteRequest {
    /// Destination path in the composition library.
    pub path: String,
    /// Serialized composition text or `"FOLDER"` placeholder.
    pub data: String,
}

/// Response payload for `db.write`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DbWriteResponse {
    /// Normalized path written to SQLite.
    pub path: String,
    /// Number of UTF-8 bytes written.
    pub size: usize,
}

/// Request parameters for `db.delete`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DbDeleteRequest {
    /// Composition path to delete.
    pub path: String,
}

/// Response payload for `db.delete`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DbDeleteResponse {
    /// `true` if a row existed and was removed, `false` if no row matched `path`.
    pub deleted: bool,
}
