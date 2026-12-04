//! Live Arma 3 display enumeration, control inspection, and UI interaction DTOs (`ui.*`).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Request parameters for `ui.list_displays`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ListDisplaysRequest {}

/// Summary of one currently open Arma 3 `Display`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DisplaySummary {
    /// Numeric display IDD (`ctrlIDD`).
    pub idd: i32,
    /// Engine string representation (`str _display`, for example `"Display #52"`).
    pub display_str: String,
    /// Total control count on this display (`count allControls _display`).
    pub control_count: usize,
    /// Heuristic title or first visible non-empty text control on the display.
    #[serde(default)]
    pub title_hint: String,
}

/// Response payload for `ui.list_displays`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ListDisplaysResponse {
    /// All currently open displays returned by `allDisplays`.
    pub displays: Vec<DisplaySummary>,
}

/// Request parameters for `ui.inspect_display`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct InspectDisplayRequest {
    /// Numeric display IDD to inspect (for example `52` for MP Setup, `132` for Host Settings, `313` for 3DEN).
    pub idd: i32,
    /// When `true` (default), return only controls where `ctrlShown` is true.
    #[serde(default = "default_true")]
    pub only_shown: bool,
    /// When `true`, include listbox/combobox items for controls that have list entries (capped to 64 items per control).
    #[serde(default)]
    pub include_list_items: bool,
}

/// Summary of one UI control inside an Arma 3 `Display`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ControlSummary {
    /// Numeric control IDC (`ctrlIDC`).
    pub idc: i32,
    /// Config class name (`ctrlClassName`).
    #[serde(default)]
    pub class_name: String,
    /// Engine control type integer (`ctrlType`).
    pub ctrl_type: i32,
    /// Current control text (`ctrlText`).
    #[serde(default)]
    pub text: String,
    /// Current control tooltip (`ctrlTooltip`), if any.
    #[serde(default)]
    pub tooltip: String,
    /// `true` when `ctrlShown` is true.
    pub shown: bool,
    /// `true` when `ctrlEnabled` is true.
    pub enabled: bool,
    /// Screen rectangle `[x, y, w, h]` (`ctrlPosition`).
    #[serde(default)]
    pub position: Vec<f64>,
    /// Selected listbox/combobox index (`lbCurSel`), if applicable (`-1` if unselected).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lb_cur_sel: Option<i32>,
    /// Listbox/combobox item texts when `include_list_items == true`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lb_items: Vec<String>,
    /// Selected treeview path (`tvCurSel`), if applicable.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tv_cur_sel: Vec<i32>,
}

/// Response payload for `ui.inspect_display`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct InspectDisplayResponse {
    /// Inspected display IDD.
    pub idd: i32,
    /// `true` if `findDisplay idd` resolved to a non-null display.
    pub found: bool,
    /// Controls on the display matching the filter.
    pub controls: Vec<ControlSummary>,
}

/// UI interaction operation for `ui.interact`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum UiInteractAction {
    /// Trigger a button or activatable control (`ctrlActivate`).
    Activate,
    /// Set text on an edit box or text control (`ctrlSetText`).
    SetText,
    /// Select a listbox row by zero-based `index` (`lbSetCurSel`).
    LbSetCurSel,
    /// Select a treeview item by `tree_path` (`tvSetCurSel`).
    TvSetCurSel,
    /// Toggle a checkbox state (`cbSetChecked` via `index != 0`).
    CbSetChecked,
    /// Move UI focus to a control (`ctrlSetFocus`).
    SetFocus,
    /// Close the display with `exit_code` (`closeDisplay`, default `2`).
    CloseDisplay,
    /// Post a native keyboard press to this Arma 3 window (focuses `idc` first when provided).
    SendKey,
    /// Post a native double-click onto control `idc` (or listbox row `index` inside `idc`).
    DoubleClick,
}

/// Request parameters for `ui.interact`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct UiInteractRequest {
    /// Target display IDD (`findDisplay idd`).
    pub idd: i32,
    /// Target control IDC (`displayCtrl idc`); required for all actions except `close_display` and `send_key`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idc: Option<i32>,
    /// Interaction to perform on the display or control.
    pub action: UiInteractAction,
    /// Text argument for `set_text`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Key name (`"enter"`, `"escape"`, `"space"`, `"tab"`, `"up"`, `"down"`, `"left"`, `"right"`) or numeric VK code for `send_key`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Index/boolean argument for `lb_set_cur_sel`, `cb_set_checked`, or listbox row `double_click`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub index: Option<i32>,
    /// Path argument for `tv_set_cur_sel` (for example `[0, 1]`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tree_path: Option<Vec<i32>>,
    /// Exit code argument for `close_display` (default `2`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit_code: Option<i32>,
}

/// Response payload for `ui.interact`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct UiInteractResponse {
    /// `true` when the display/control was found and the interaction executed.
    pub ok: bool,
    /// Diagnostic summary of the action performed or why it failed.
    pub message: String,
}

fn default_true() -> bool {
    true
}
