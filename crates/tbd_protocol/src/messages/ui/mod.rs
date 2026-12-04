//! Payloads for the `ui.*` live Arma 3 display/control inspection and interaction subsystem.

pub mod ui_automation;

pub use ui_automation::{
    ControlSummary, DisplaySummary, InspectDisplayRequest, InspectDisplayResponse,
    ListDisplaysRequest, ListDisplaysResponse, UiInteractAction, UiInteractRequest,
    UiInteractResponse,
};
