//! Structured snapshot of one live Arma 3 display and its controls.

use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};

/// Deserializes an IDC that SQF's `toJSON` may write as a float (it uses float notation for
/// values of a million and above, such as 3DEN's `6900000`).
pub fn sqf_idc<'de, D: Deserializer<'de>>(deserializer: D) -> Result<i32, D::Error> {
    let raw = f64::deserialize(deserializer)?;
    if raw.fract() == 0.0 && raw >= f64::from(i32::MIN) && raw <= f64::from(i32::MAX) {
        Ok(raw as i32)
    } else {
        Err(serde::de::Error::custom(format!("IDC {raw} is not an i32")))
    }
}

/// Current position and range of a slider control (`CT_SLIDER` / `CT_XSLIDER`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SliderState {
    /// Current slider position.
    pub value: f64,
    /// Lowest allowed position.
    pub min: f64,
    /// Highest allowed position.
    pub max: f64,
}

/// One control of a live display with its current state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ScreenControl {
    /// Control IDC (`-1` for controls without an IDC).
    #[serde(deserialize_with = "sqf_idc")]
    pub idc: i32,
    /// Config class name of the control (stable across languages; use it to target controls).
    pub class_name: String,
    /// Engine control type (`1` button, `2` edit, `3`/`43` slider, `4` combo, `5` listbox, `16` shortcut button, `42` xlistbox, `77` checkbox, ...).
    pub ctrl_type: i32,
    /// Visible text (button label, edit contents, or static text).
    #[serde(default)]
    pub text: String,
    /// Tooltip text.
    #[serde(default)]
    pub tooltip: String,
    /// `true` when the control accepts input.
    pub enabled: bool,
    /// `true` when the control is visible.
    pub shown: bool,
    /// Checked state of checkbox controls.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checked: Option<bool>,
    /// Selected row of list, combo, xlistbox, and toolbox controls.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected_index: Option<i32>,
    /// Row labels of list, combo, xlistbox, and toolbox controls (capped at 256 rows).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<String>,
    /// Slider position and range.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slider: Option<SliderState>,
}

/// Structured snapshot of one open display.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ScreenSnapshot {
    /// Display IDD.
    pub idd: i32,
    /// Config class of the display (for example `"RscDisplayMain"`), or `""` when unknown.
    #[serde(default)]
    pub display_class: String,
    /// Controls in engine order (hidden controls only when requested).
    #[serde(default)]
    pub controls: Vec<ScreenControl>,
}

/// Selects a control by IDC or by config class name (class name wins when both are given).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ControlTarget {
    /// Control IDC.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idc: Option<i32>,
    /// Control config class name (for example `"ServerBrowser"` or `"ButtonAbort"`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class_name: Option<String>,
}
