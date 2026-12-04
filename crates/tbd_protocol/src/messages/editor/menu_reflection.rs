//! Live 3DEN menu bar and toolbar reflection DTOs (`editor.list_menu`, `editor.invoke_menu`).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Request parameters for `editor.list_menu`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct EditorListMenuRequest {}

/// One menu bar entry (separators are omitted).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct EditorMenuItem {
    /// Index path in the live menu strip (pass to `editor.invoke_menu`).
    pub path: Vec<i32>,
    /// Menu item class from `Display3DEN >> Controls >> MenuStrip >> Items` (falls back to the item data for script-added entries).
    pub class_name: String,
    /// Visible label.
    pub text: String,
    /// Item data (usually the 3DEN action name).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub data: String,
    /// SQF action string, when the item has one.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub action: String,
    /// `true` when the item can be invoked now.
    pub enabled: bool,
    /// `true` when the item shows a check mark.
    pub checked: bool,
    /// Child items of submenus.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<EditorMenuItem>,
}

/// One toolbar button.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct EditorToolbarButton {
    /// Button IDC (pass as `toolbar_idc` to `editor.invoke_menu`).
    #[serde(deserialize_with = "crate::messages::screens::sqf_idc")]
    pub idc: i32,
    /// Config class of the button.
    pub class_name: String,
    /// Tooltip text.
    #[serde(default)]
    pub tooltip: String,
    /// `true` when the button can be pressed now.
    pub enabled: bool,
    /// `true` when the button is visible.
    pub shown: bool,
}

/// Response payload for `editor.list_menu`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct EditorMenuResponse {
    /// `false` when the 3DEN editor is not open.
    pub available: bool,
    /// Top-level menus with their items.
    #[serde(default)]
    pub menu: Vec<EditorMenuItem>,
    /// Toolbar buttons.
    #[serde(default)]
    pub toolbar: Vec<EditorToolbarButton>,
}

/// Request parameters for `editor.invoke_menu`. Give exactly one of `class_name`, `path`, or `toolbar_idc`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct EditorInvokeMenuRequest {
    /// Menu item class (or data) from `editor.list_menu`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class_name: Option<String>,
    /// Menu item index path from `editor.list_menu`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<Vec<i32>>,
    /// Toolbar button IDC from `editor.list_menu`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub toolbar_idc: Option<i32>,
}

/// Response payload for `editor.invoke_menu`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct EditorInvokeMenuResponse {
    /// `true` when the item was found, enabled, and invoked.
    pub ok: bool,
    /// Diagnostic status (`"invoked"`, `"not_found"`, `"disabled"`, `"not_in_editor"`, `"ambiguous"`).
    pub status: String,
    /// Human-readable detail.
    pub message: String,
    /// Open display IDDs after invoking (shows dialogs the item opened).
    #[serde(default)]
    pub active_display_idds: Vec<i32>,
}
