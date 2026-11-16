//! Core runtime, SQLite composition store, schema migrations, chunked transfer
//! session cache, and asynchronous callback bridge for TBD 3den Tools.

#![deny(missing_docs)]

pub mod callback;
pub mod chunk_store;
pub mod db;
pub mod router;

pub use callback::{CallbackBridge, EngineCallbackSink, EXTENSION_CALLBACK_NAME};
pub use chunk_store::{ChunkStore, MAX_CACHED_TRANSFERS};
pub use db::{
    DbConfig, DbManager, CANONICAL_DB_FILENAME, CURRENT_SCHEMA_VERSION, DEFAULT_MAX_DB_BYTES,
    LEGACY_DB_FILENAME,
};
pub use router::{DispatchOutcome, Runtime};
