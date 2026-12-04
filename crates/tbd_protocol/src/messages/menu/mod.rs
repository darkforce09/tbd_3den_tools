//! Payloads for the `menu.*` deterministic main menu, server browser, and pause menu subsystem.

pub mod menu_navigation;

pub use menu_navigation::{
    MenuActivateRequest, MenuActivateResponse, MenuGetStateRequest, MenuServerBrowserAction,
    MenuServerBrowserRequest, MenuServerBrowserResponse, MenuStateResponse, ServerBrowserState,
    ServerRow,
};
