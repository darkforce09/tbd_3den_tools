//! Mission-level and entity `Cfg3DEN` attribute DTOs (`attributes.*`).

use crate::messages::screens::{ControlTarget, ScreenSnapshot};
use crate::messages::settings::SettingOption;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Editing control family of an attribute, derived from its `Cfg3DEN >> Attributes` control ancestry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AttributeKind {
    /// Boolean checkbox.
    Checkbox,
    /// Combo or toolbox with fixed `options`.
    List,
    /// Number within `min..=max`.
    Slider,
    /// Free text or number.
    Edit,
    /// SQF code string.
    Expression,
    /// Scripted control without a recognized base class; use `attributes.dialog` to edit it.
    Custom,
}

/// One attribute with its control description and current value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AttributeEntry {
    /// Config class of the attribute.
    pub class_name: String,
    /// Property key used by `get3DENAttribute` / `set3DENMissionAttribute` (pass to `attributes.set`).
    pub property: String,
    /// Visible label.
    #[serde(default)]
    pub display_name: String,
    /// Tooltip text.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tooltip: String,
    /// `Cfg3DEN >> Attributes` control class (for example `"Checkbox"`, `"Combo"`, `"Slider"`).
    pub control: String,
    /// Editing control family.
    pub kind: AttributeKind,
    /// Allowed values of list attributes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<SettingOption>,
    /// Lowest allowed slider value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    /// Highest allowed slider value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    /// Current value (`null` when the attribute does not apply to the entity).
    #[serde(default)]
    pub value: Value,
}

/// One attribute category (a collapsible section of the attributes dialog).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AttributeCategory {
    /// Config class of the category.
    pub class_name: String,
    /// Visible category title.
    #[serde(default)]
    pub display_name: String,
    /// Attributes in dialog order.
    pub attributes: Vec<AttributeEntry>,
}

/// Request parameters for `attributes.list`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AttributesListRequest {
    /// Mission section (`"Scenario"`, `"Intel"`, `"Multiplayer"`, `"GarbageCollection"`, `"Preferences"`, or any modded `Cfg3DEN >> Mission` class) or entity type (`"Object"`, `"Group"`, `"Trigger"`, `"Waypoint"`, `"Logic"`, `"Marker"`, `"Layer"`, `"Comment"`). Omit to list the scopes only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    /// Entity whose attributes and values to read (entity scopes; default: first selected entity of that type).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entity_id: Option<i64>,
}

/// Response payload for `attributes.list`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AttributesListResponse {
    /// Mission sections found in `Cfg3DEN >> Mission`.
    pub mission_scopes: Vec<String>,
    /// Entity types with attribute categories in `Cfg3DEN`.
    pub entity_scopes: Vec<String>,
    /// Scope that was listed (`""` when only scopes were requested).
    #[serde(default)]
    pub scope: String,
    /// Entity whose values were read, for entity scopes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entity_id: Option<i64>,
    /// Categories with attributes and current values.
    #[serde(default)]
    pub categories: Vec<AttributeCategory>,
    /// Diagnostic detail (for example when no entity of the scope is selected).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub message: String,
}

/// Request parameters for `attributes.get`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AttributesGetRequest {
    /// Mission section or entity type (see `attributes.list`).
    pub scope: String,
    /// Entities to read (entity scopes; default: current selection of that type).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entity_ids: Vec<i64>,
    /// Properties to read.
    pub properties: Vec<String>,
}

/// One attribute value of one entity (or of the mission).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AttributeValue {
    /// Entity ID, or `null` for mission attributes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entity_id: Option<i64>,
    /// Property key.
    pub property: String,
    /// Current value (`null` when the property does not exist on the target).
    pub value: Value,
}

/// Response payload for `attributes.get`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AttributesGetResponse {
    /// Values in entity-major, property-minor order.
    pub values: Vec<AttributeValue>,
}

/// One attribute change for `attributes.set`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AttributeChange {
    /// Property key.
    pub property: String,
    /// New value (list attributes: option value or exact option label).
    pub value: Value,
}

/// Request parameters for `attributes.set`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AttributesSetRequest {
    /// Mission section or entity type (see `attributes.list`).
    pub scope: String,
    /// Entities to change (entity scopes; default: current selection of that type).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entity_ids: Vec<i64>,
    /// Changes, validated against the attribute's options and range before anything is written.
    pub values: Vec<AttributeChange>,
    /// Undo-history label (entity changes form one `Ctrl+Z` step; 3DEN keeps mission attribute changes out of its undo history, so restore them from `before`).
    #[serde(default = "default_history_title")]
    pub history_title: String,
}

/// Outcome of one attribute change.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AttributeSetResult {
    /// Entity ID, or `null` for mission attributes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entity_id: Option<i64>,
    /// Property key.
    pub property: String,
    /// `true` when the re-read value equals the written value.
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

/// Response payload for `attributes.set`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AttributesSetResponse {
    /// `true` when every change was applied and verified.
    pub ok: bool,
    /// Per-entity, per-property outcomes.
    pub results: Vec<AttributeSetResult>,
}

/// Step of the live attributes dialog (`Display3DENEditAttributes`, IDD 315) fallback.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AttributesDialogAction {
    /// Open the dialog for `scope` (mission section, or the given/selected entities).
    Open,
    /// Snapshot the open dialog.
    Inspect,
    /// Set the value control of one attribute row (`property`) or of a control (`idc` / `class_name`).
    Set,
    /// Press OK so every attribute's own save expression runs (waits for the dialog to close).
    Confirm,
    /// Press Cancel (waits for the dialog to close).
    Cancel,
}

/// Request parameters for `attributes.dialog`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AttributesDialogRequest {
    /// Dialog step.
    pub action: AttributesDialogAction,
    /// Mission section or entity type for `open`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    /// Entities for `open` with an entity scope (default: current selection).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entity_ids: Vec<i64>,
    /// Attribute row to change for `set`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub property: Option<String>,
    /// Control to change for `set` when no `property` is given.
    #[serde(flatten)]
    pub target: ControlTarget,
    /// Value for `set` (checkbox: boolean; list: row index; slider: number; edit: text).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<Value>,
}

/// Response payload for `attributes.dialog`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AttributesDialogResponse {
    /// `true` when the step succeeded.
    pub ok: bool,
    /// Diagnostic detail.
    pub message: String,
    /// Dialog snapshot after the step (absent once closed).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dialog: Option<ScreenSnapshot>,
    /// Properties of the dialog's attribute rows in display order (targets for `set` with `property`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rows: Vec<String>,
}

fn default_history_title() -> String {
    "AI Bridge: Attributes".to_string()
}
