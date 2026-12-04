//! Validation of requested setting and attribute values against the allowed options and
//! ranges reported by the game, so invalid writes are rejected before touching Arma.

use serde_json::{Value, json};
use tbd_protocol::messages::attributes::AttributeKind;
use tbd_protocol::messages::settings::{SettingKind, SettingOption};

/// Value constraint of one setting or attribute.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ValueRule<'a> {
    /// Boolean (`0`/`1` accepted).
    Checkbox,
    /// One of the options, by option value or exact label.
    List(&'a [SettingOption]),
    /// Number within the optional bounds.
    Number {
        /// Inclusive lower bound.
        min: Option<f64>,
        /// Inclusive upper bound.
        max: Option<f64>,
    },
    /// Free text; numbers and arrays (position/vector edit fields) are accepted as-is.
    Text,
    /// RGB or RGBA array of `0..=1` numbers.
    Color,
    /// No constraint known.
    Any,
}

impl<'a> ValueRule<'a> {
    /// Rule for a settings entry.
    pub(crate) fn for_setting(
        kind: SettingKind,
        options: &'a [SettingOption],
        min: Option<f64>,
        max: Option<f64>,
    ) -> Self {
        match kind {
            SettingKind::Checkbox => Self::Checkbox,
            SettingKind::List if !options.is_empty() => Self::List(options),
            SettingKind::List => Self::Any,
            SettingKind::Slider | SettingKind::Time => Self::Number { min, max },
            SettingKind::Edit => Self::Text,
            SettingKind::Color => Self::Color,
            SettingKind::Keybind => Self::Any,
        }
    }

    /// Rule for a `Cfg3DEN` attribute.
    pub(crate) fn for_attribute(
        kind: AttributeKind,
        options: &'a [SettingOption],
        min: Option<f64>,
        max: Option<f64>,
    ) -> Self {
        match kind {
            AttributeKind::Checkbox => Self::Checkbox,
            AttributeKind::List if !options.is_empty() => Self::List(options),
            AttributeKind::Slider => Self::Number { min, max },
            AttributeKind::Edit | AttributeKind::Expression => Self::Text,
            AttributeKind::List | AttributeKind::Custom => Self::Any,
        }
    }
}

/// Checks `value` against `rule` and returns the normalized value to write.
pub(crate) fn validate_value(rule: &ValueRule<'_>, value: &Value) -> Result<Value, String> {
    match rule {
        ValueRule::Checkbox => match value {
            Value::Bool(b) => Ok(Value::Bool(*b)),
            Value::Number(n) if n.as_f64() == Some(0.0) => Ok(Value::Bool(false)),
            Value::Number(n) if n.as_f64() == Some(1.0) => Ok(Value::Bool(true)),
            other => Err(format!("expected a boolean, got {other}")),
        },
        ValueRule::List(options) => {
            if let Some(opt) = options.iter().find(|o| values_equal(&o.value, value)) {
                return Ok(opt.value.clone());
            }
            if let Some(label) = value.as_str()
                && let Some(opt) = options.iter().find(|o| o.label == label)
            {
                return Ok(opt.value.clone());
            }
            let allowed: Vec<String> = options
                .iter()
                .map(|o| format!("{} ({})", o.value, o.label))
                .collect();
            Err(format!(
                "{value} is not one of the options: {}",
                allowed.join(", ")
            ))
        }
        ValueRule::Number { min, max } => {
            let n = value
                .as_f64()
                .ok_or_else(|| format!("expected a number, got {value}"))?;
            if let Some(lo) = min
                && n < *lo
            {
                return Err(format!("{n} is below the minimum {lo}"));
            }
            if let Some(hi) = max
                && n > *hi
            {
                return Err(format!("{n} is above the maximum {hi}"));
            }
            Ok(json!(n))
        }
        ValueRule::Text => match value {
            Value::String(_) | Value::Number(_) | Value::Array(_) => Ok(value.clone()),
            other => Err(format!("expected text, a number, or an array, got {other}")),
        },
        ValueRule::Color => {
            let parts = value.as_array().ok_or_else(|| {
                format!("expected an [r, g, b] or [r, g, b, a] array, got {value}")
            })?;
            let in_range = parts
                .iter()
                .all(|p| p.as_f64().is_some_and(|c| (0.0..=1.0).contains(&c)));
            if (parts.len() == 3 || parts.len() == 4) && in_range {
                Ok(value.clone())
            } else {
                Err(format!(
                    "expected 3 or 4 numbers between 0 and 1, got {value}"
                ))
            }
        }
        ValueRule::Any => Ok(value.clone()),
    }
}

/// Compares two JSON values, treating integer and float encodings of one number as equal.
pub(crate) fn values_equal(a: &Value, b: &Value) -> bool {
    match (a.as_f64(), b.as_f64()) {
        (Some(x), Some(y)) => (x - y).abs() < 1e-6,
        _ => a == b,
    }
}
