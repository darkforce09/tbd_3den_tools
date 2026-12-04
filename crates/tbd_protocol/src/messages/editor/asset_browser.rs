//! Live 3DEN asset browser reflection DTOs (`editor.get_asset_browser`, `editor.set_asset_mode`).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Asset browser edit mode (the six 3DEN placement modes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum EditorAssetMode {
    /// Objects (units, vehicles, props).
    Object,
    /// Groups.
    Group,
    /// Triggers.
    Trigger,
    /// Waypoints.
    Waypoint,
    /// Systems (logics and modules).
    Module,
    /// Markers.
    Marker,
}

/// One asset tree control of the right panel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AssetTreeInfo {
    /// Tree class (for example `"CreateObjectWEST"`, `"CreateGroupEAST"`, `"CreateObjectModule"`, `"CreateMarkerArea"`).
    pub class_name: String,
    /// Tree IDC.
    #[serde(deserialize_with = "crate::messages::screens::sqf_idc")]
    pub idc: i32,
    /// `true` for the tree of the current mode and submode.
    pub shown: bool,
}

/// One asset tree row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AssetTreeEntry {
    /// Index path inside the tree.
    pub path: Vec<i32>,
    /// Visible label.
    pub text: String,
    /// Row data: the placeable class name on leaves (pass to `editor.apply_ops` `create_entity`), faction/category key on folders.
    #[serde(default)]
    pub data: String,
    /// Number of child rows (`0` on leaves).
    pub child_count: i32,
}

/// Request parameters for `editor.get_asset_browser`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct EditorAssetBrowserRequest {
    /// Tree to read (default: the shown tree).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tree: Option<String>,
    /// Start below this path (default: tree root).
    #[serde(default)]
    pub path: Vec<i32>,
    /// Levels below `path` to return (`1..=8`, default `2`); ignored while `search` is set.
    #[serde(default = "default_depth")]
    pub depth: u32,
    /// Case-insensitive substring matched against row text and data across the whole subtree.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
    /// Maximum rows to return (`1..=5000`, default `500`).
    #[serde(default = "default_max_entries")]
    pub max_entries: u32,
}

impl Default for EditorAssetBrowserRequest {
    fn default() -> Self {
        Self {
            tree: None,
            path: Vec::new(),
            depth: default_depth(),
            search: None,
            max_entries: default_max_entries(),
        }
    }
}

/// Response payload for `editor.get_asset_browser`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct EditorAssetBrowserResponse {
    /// `false` when the 3DEN editor is not open.
    pub available: bool,
    /// Active edit mode.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<EditorAssetMode>,
    /// Active submode index (`0`-based; for objects and groups the side tab).
    #[serde(default)]
    pub submode: i32,
    /// Every asset tree of the right panel.
    #[serde(default)]
    pub trees: Vec<AssetTreeInfo>,
    /// Tree that was read.
    #[serde(default)]
    pub tree: String,
    /// Rows in depth-first order.
    #[serde(default)]
    pub entries: Vec<AssetTreeEntry>,
    /// `true` when `max_entries` cut the result short.
    #[serde(default)]
    pub truncated: bool,
}

/// Request parameters for `editor.set_asset_mode`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct EditorSetAssetModeRequest {
    /// Edit mode to activate.
    pub mode: EditorAssetMode,
    /// Submode index to activate (`0`-based).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub submode: Option<i32>,
}

/// Response payload for `editor.set_asset_mode`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct EditorSetAssetModeResponse {
    /// `true` when the requested mode and submode are verified active.
    pub ok: bool,
    /// Human-readable detail.
    pub message: String,
    /// Active mode after the change.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<EditorAssetMode>,
    /// Active submode after the change.
    #[serde(default)]
    pub submode: i32,
    /// Tree shown after the change.
    #[serde(default)]
    pub tree: String,
}

fn default_depth() -> u32 {
    2
}

fn default_max_entries() -> u32 {
    500
}
