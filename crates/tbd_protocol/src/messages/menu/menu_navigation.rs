//! Deterministic Arma 3 menu screen DTOs (`menu.*`): main menu, server browser, and pause menu.

use crate::messages::screens::{ControlTarget, ScreenSnapshot};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Request parameters for `menu.get_state`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct MenuGetStateRequest {
    /// Include hidden controls (collapsed submenus, inactive tabs) in the snapshot.
    #[serde(default)]
    pub include_hidden: bool,
}

/// One row of the server browser session list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ServerRow {
    /// Zero-based row index (pass to `menu.server_browser` `select_row` / `join`).
    pub row_index: i32,
    /// Row text as shown in the session list.
    pub text: String,
}

/// Server browser (`RscDisplayMultiplayer`) extras beyond the generic control snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ServerBrowserState {
    /// Tab buttons (`class_name` starting with `Tab`), in display order.
    pub tabs: Vec<String>,
    /// Session list rows.
    pub rows: Vec<ServerRow>,
    /// Selected row index (`-1` when none).
    pub selected_row: i32,
    /// Detail lines of the selected server (host, mission, players, version, mods, ...).
    #[serde(default)]
    pub details: Vec<String>,
}

/// Response payload for `menu.get_state`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct MenuStateResponse {
    /// Top screen kind (`"main_menu"`, `"server_browser"`, `"pause"`, `"options"`, `"direct_connect"`, `"password"`, `"lobby"`, `"eden_editor"`, `"mission"`, `"other"`).
    pub screen: String,
    /// IDDs of every open display, bottom to top.
    pub active_display_idds: Vec<i32>,
    /// Snapshot of the top display, when one is open.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display: Option<ScreenSnapshot>,
    /// Server browser rows and details when the server browser is open.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub server_browser: Option<ServerBrowserState>,
}

/// Request parameters for `menu.activate`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct MenuActivateRequest {
    /// Control to activate (button, shortcut button, or active text) on the target display.
    #[serde(flatten)]
    pub target: ControlTarget,
    /// Display IDD that owns the control (default: the top display).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idd: Option<i32>,
    /// Press with a real mouse click at the control's centre instead of `ctrlActivate`, for engine buttons whose native handler ignores `ctrlActivate` (for example Direct Connect).
    #[serde(default)]
    pub click: bool,
    /// Milliseconds to wait for the open displays to change after activation (`0..=15000`, default `1500`).
    #[serde(default = "default_wait_ms")]
    pub wait_ms: u64,
}

/// Response payload for `menu.activate`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct MenuActivateResponse {
    /// `true` when the control was found, enabled, and activated.
    pub ok: bool,
    /// Diagnostic status (`"activated"`, `"not_found"`, `"disabled"`, `"no_display"`).
    pub status: String,
    /// Human-readable detail.
    pub message: String,
    /// Menu state after the wait.
    pub state: MenuStateResponse,
}

/// Server browser action for `menu.server_browser`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum MenuServerBrowserAction {
    /// Activate a tab button (`tab` = class name such as `"TabLAN"` or `"TabInternet"`).
    SetTab,
    /// Select a session row (`row_index`).
    SelectRow,
    /// Select a session row (`row_index`) and press Join.
    Join,
    /// Open Direct Connect, enter `ip`/`port`, confirm, and answer the password prompt with `password` when one opens.
    DirectConnect,
}

/// Request parameters for `menu.server_browser`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct MenuServerBrowserRequest {
    /// Action to perform.
    pub action: MenuServerBrowserAction,
    /// Tab button class name for `set_tab`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tab: Option<String>,
    /// Session row for `select_row` / `join`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub row_index: Option<i32>,
    /// Server address for `direct_connect`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ip: Option<String>,
    /// Server port for `direct_connect` (default `2302`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    /// Server password for `direct_connect` / `join`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    /// Milliseconds to wait for each screen transition (`0..=15000`, default `3000`).
    #[serde(default = "default_browser_wait_ms")]
    pub wait_ms: u64,
}

/// Response payload for `menu.server_browser`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct MenuServerBrowserResponse {
    /// `true` when every step of the action succeeded.
    pub ok: bool,
    /// Diagnostic status (`"done"`, `"not_in_server_browser"`, `"not_found"`, `"password_required"`, `"not_confirmed"`, `"timeout"`).
    pub status: String,
    /// Human-readable detail.
    pub message: String,
    /// Menu state after the action.
    pub state: MenuStateResponse,
}

fn default_wait_ms() -> u64 {
    1500
}

fn default_browser_wait_ms() -> u64 {
    3000
}
