//! Request and response payloads for the modset-agnostic `assets.*` `CfgVehicles`
//! catalog and physics inspection subsystem.

pub mod asset_catalog;

pub use asset_catalog::{
    AssetSummary, AssetsSearchRequest, AssetsSearchResponse, VehicleSpecRequest,
    VehicleSpecResponse,
};
