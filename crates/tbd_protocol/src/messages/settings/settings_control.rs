//! Deterministic Arma 3 options and CBA settings DTOs (`settings.*`).

use crate::messages::screens::ScreenSnapshot;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Settings category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SettingsCategory {
    /// Video options (`RscDisplayOptionsVideo`).
    Video,
    /// Audio options (`RscDisplayOptionsAudio`).
    Audio,
    /// Game options (`RscDisplayGameOptions`).
    Game,
    /// Key bindings (read-only; actions from `UserActionGroups`).
    Controls,
    /// CBA Addon Options (every `CBA_fnc_addSetting` setting of the loaded mods).
    Cba,
}

impl SettingsCategory {
    /// Wire name of the category (`"video"`, `"audio"`, `"game"`, `"controls"`, `"cba"`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Video => "video",
            Self::Audio => "audio",
            Self::Game => "game",
            Self::Controls => "controls",
            Self::Cba => "cba",
        }
    }
}

/// Request parameters for `settings.list_categories`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SettingsListCategoriesRequest {}

/// One settings category and whether it can be read right now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SettingsCategoryInfo {
    /// Category key.
    pub category: SettingsCategory,
    /// Display class that edits this category (`""` for CBA, which is read through its API).
    pub display_class: String,
    /// `true` when `settings.get` / `settings.set` can run on the current screen.
    pub available: bool,
    /// Why the category is unavailable, when it is.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub reason: String,
}

/// Response payload for `settings.list_categories`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SettingsListCategoriesResponse {
    /// Every category in fixed order.
    pub categories: Vec<SettingsCategoryInfo>,
}

/// Value type of one setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SettingKind {
    /// Boolean toggle.
    Checkbox,
    /// One of `options`; set by option index or exact option label.
    List,
    /// Number within `min..=max`.
    Slider,
    /// Free text.
    Edit,
    /// RGB or RGBA array of `0..=1` numbers (CBA).
    Color,
    /// Seconds within `min..=max` (CBA).
    Time,
    /// Key binding (read-only: Arma's key-capture dialog only accepts physical keyboard input); `value` lists the bound key names.
    Keybind,
}

/// One allowed value of a list setting.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SettingOption {
    /// Value stored when this option is chosen (row index for engine options).
    pub value: Value,
    /// Visible label.
    pub label: String,
}

/// One setting with its current value and allowed range.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SettingEntry {
    /// Stable key to pass to `settings.set` (control class suffix, action name, or CBA setting name).
    pub key: String,
    /// Visible label.
    #[serde(default)]
    pub label: String,
    /// Tooltip or description.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tooltip: String,
    /// Group or CBA addon category.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub group: String,
    /// Value type.
    pub kind: SettingKind,
    /// Current value.
    pub value: Value,
    /// Allowed values of list settings.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<SettingOption>,
    /// Lowest allowed number for slider and time settings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    /// Highest allowed number for slider and time settings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    /// `false` when the control is disabled or the setting is locked by a higher-priority source.
    pub editable: bool,
}

/// Request parameters for `settings.get`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SettingsGetRequest {
    /// Category to read.
    pub category: SettingsCategory,
    /// Keep the options display open after reading (default `false`: a display opened by this call is cancelled again).
    #[serde(default)]
    pub keep_open: bool,
    /// Case-insensitive substring filter on key, label, and group.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
}

/// Response payload for `settings.get`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SettingsGetResponse {
    /// Category that was read.
    pub category: SettingsCategory,
    /// `false` when the category cannot be read on the current screen.
    pub available: bool,
    /// Why the category is unavailable, when it is.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub message: String,
    /// Settings with current values.
    #[serde(default)]
    pub entries: Vec<SettingEntry>,
    /// Snapshot of the options display (engine categories only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display: Option<ScreenSnapshot>,
}

/// One requested change for `settings.set`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SettingValue {
    /// Setting key from `settings.get`.
    pub key: String,
    /// New value (list: option value or exact label; slider/time: number; checkbox: boolean; edit: text; color: `[r, g, b(, a)]`).
    pub value: Value,
}

/// Request parameters for `settings.set`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SettingsSetRequest {
    /// Category to change.
    pub category: SettingsCategory,
    /// Changes to apply in order.
    pub values: Vec<SettingValue>,
    /// CBA source to write (`"client"`, `"mission"`, or `"server"`; default `"client"`).
    #[serde(default = "default_cba_source")]
    pub cba_source: String,
    /// Confirm the options display with OK after setting (default `true`; `false` leaves it open for review).
    #[serde(default = "default_true")]
    pub apply: bool,
}

/// Outcome of one change in `settings.set`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SettingSetResult {
    /// Setting key.
    pub key: String,
    /// `true` when the re-read value equals the requested value.
    pub ok: bool,
    /// Value before the change.
    #[serde(default)]
    pub before: Value,
    /// Value read back after the change.
    #[serde(default)]
    pub after: Value,
    /// Diagnostic detail.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub message: String,
}

/// Response payload for `settings.set`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SettingsSetResponse {
    /// `true` when every change was applied and verified.
    pub ok: bool,
    /// Per-change outcomes in request order.
    pub results: Vec<SettingSetResult>,
}

fn default_cba_source() -> String {
    "client".to_string()
}

fn default_true() -> bool {
    true
}
