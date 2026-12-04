//! Request and response payloads for the `db.*` composition library subsystem.

pub mod library_crud;

pub use library_crud::{
    DbDeleteRequest, DbDeleteResponse, DbListResponse, DbReadRequest, DbReadResponse,
    DbWriteRequest, DbWriteResponse,
};
