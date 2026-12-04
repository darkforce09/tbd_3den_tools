//! Payloads for the `attributes.*` structured `Cfg3DEN` attribute inspection and editing subsystem.

pub mod eden_attributes;

pub use eden_attributes::{
    AttributeCategory, AttributeChange, AttributeEntry, AttributeKind, AttributeSetResult,
    AttributeValue, AttributesDialogAction, AttributesDialogRequest, AttributesDialogResponse,
    AttributesGetRequest, AttributesGetResponse, AttributesListRequest, AttributesListResponse,
    AttributesSetRequest, AttributesSetResponse,
};
