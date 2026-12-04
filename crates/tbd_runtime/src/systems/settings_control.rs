//! System handling `settings.*`: video, audio, and game options through their real
//! options displays, read-only key bindings, and CBA Addon Options through the CBA API.
//!
//! Engine options only persist through their own dialog: list controls are set directly,
//! while sliders are positioned in SQF and committed here with one real arrow key on the
//! focused slider (the engine ignores programmatic slider moves until it sees input).

use crate::resources::WorldResources;
use crate::systems::screen_support::{args, decode, open_display_idds, wait_for_display_change};
use crate::systems::value_validation::{ValueRule, validate_value, values_equal};
use crate::systems::{parse_params, to_json_val};
use serde_json::{Value, json};
use std::time::Duration;
use tbd_protocol::messages::settings::{
    SettingEntry, SettingKind, SettingSetResult, SettingsCategory, SettingsGetRequest,
    SettingsGetResponse, SettingsListCategoriesRequest, SettingsListCategoriesResponse,
    SettingsSetRequest, SettingsSetResponse,
};
use tbd_protocol::{ErrorCode, ProtocolError};

const VK_RIGHT: u16 = 0x27;
const OPEN_ATTEMPTS: usize = 3;
const OPEN_WAIT_MS: u64 = 3000;

/// Dispatches `settings.*` requests.
pub fn dispatch(
    resources: &WorldResources,
    action: &str,
    params: Value,
) -> Result<Value, ProtocolError> {
    match action {
        "list_categories" => {
            let _: SettingsListCategoriesRequest =
                parse_params("settings.list_categories", params)?;
            let resp: SettingsListCategoriesResponse = decode(
                "settings_categories",
                resources.bridge_rpc.call_sqf(
                    "settings_categories",
                    args(json!({})),
                    Duration::from_secs(10),
                )?,
            )?;
            to_json_val(resp)
        }
        "get" => {
            let req: SettingsGetRequest = parse_params("settings.get", params)?;
            to_json_val(execute_get(resources, &req)?)
        }
        "set" => {
            let req: SettingsSetRequest = parse_params("settings.set", params)?;
            to_json_val(execute_set(resources, &req)?)
        }
        other => Err(ProtocolError::new(
            ErrorCode::UnknownAction,
            format!("unknown settings action '{other}'"),
        )),
    }
}

/// Categories edited through an engine options display.
fn uses_display(category: SettingsCategory) -> bool {
    matches!(
        category,
        SettingsCategory::Video | SettingsCategory::Audio | SettingsCategory::Game
    )
}

/// Opens the options display of `category` when needed. Returns `Ok(true)` when this call
/// opened it, or the reason it cannot be opened.
fn ensure_open(
    resources: &WorldResources,
    category: SettingsCategory,
) -> Result<Result<bool, String>, ProtocolError> {
    let mut opened = false;
    for _ in 0..OPEN_ATTEMPTS {
        let before = open_display_idds(resources)?;
        let raw = resources.bridge_rpc.call_sqf(
            "settings_open",
            args(json!({ "category": category })),
            Duration::from_secs(10),
        )?;
        match raw.get("status").and_then(Value::as_str).unwrap_or("") {
            "open" => return Ok(Ok(opened)),
            "opening" => {
                opened = true;
                wait_for_display_change(resources, &before, OPEN_WAIT_MS);
            }
            _ => {
                let reason = raw
                    .get("message")
                    .and_then(Value::as_str)
                    .unwrap_or("the options display cannot be opened from this screen");
                return Ok(Err(reason.to_string()));
            }
        }
    }
    Ok(Err(format!(
        "the {} options display did not open",
        category.as_str()
    )))
}

fn close(resources: &WorldResources, category: SettingsCategory, apply: bool) {
    let before = open_display_idds(resources).unwrap_or_default();
    if resources
        .bridge_rpc
        .call_sqf(
            "settings_close",
            args(json!({ "category": category, "apply": apply })),
            Duration::from_secs(10),
        )
        .is_ok()
    {
        wait_for_display_change(resources, &before, OPEN_WAIT_MS);
    }
}

fn read_entries(
    resources: &WorldResources,
    category: SettingsCategory,
    filter: Option<&str>,
) -> Result<SettingsGetResponse, ProtocolError> {
    decode(
        "settings_get",
        resources.bridge_rpc.call_sqf(
            "settings_get",
            args(json!({ "category": category, "filter": filter })),
            Duration::from_secs(20),
        )?,
    )
}

fn execute_get(
    resources: &WorldResources,
    req: &SettingsGetRequest,
) -> Result<SettingsGetResponse, ProtocolError> {
    if !uses_display(req.category) {
        return read_entries(resources, req.category, req.filter.as_deref());
    }
    let opened = match ensure_open(resources, req.category)? {
        Ok(opened) => opened,
        Err(message) => return Ok(unavailable(req.category, message)),
    };
    let resp = read_entries(resources, req.category, req.filter.as_deref());
    if opened && !req.keep_open {
        close(resources, req.category, false);
    }
    resp
}

fn execute_set(
    resources: &WorldResources,
    req: &SettingsSetRequest,
) -> Result<SettingsSetResponse, ProtocolError> {
    if req.category == SettingsCategory::Controls {
        return Err(ProtocolError::new(
            ErrorCode::InvalidArguments,
            "key bindings are read-only: Arma's key-capture dialog only accepts physical keyboard input",
        ));
    }
    if uses_display(req.category)
        && let Err(message) = ensure_open(resources, req.category)?
    {
        return Err(ProtocolError::new(ErrorCode::InvalidArguments, message));
    }

    let current = read_entries(resources, req.category, None)?;
    if !current.available {
        return Err(ProtocolError::new(
            ErrorCode::InvalidArguments,
            current.message,
        ));
    }

    let mut results = Vec::with_capacity(req.values.len());
    for change in &req.values {
        let Some(entry) = current.entries.iter().find(|e| e.key == change.key) else {
            results.push(rejected(
                &change.key,
                Value::Null,
                format!("unknown setting '{}'", change.key),
            ));
            continue;
        };
        if !entry.editable {
            results.push(rejected(
                &change.key,
                entry.value.clone(),
                "setting is not editable now".to_string(),
            ));
            continue;
        }
        let rule = ValueRule::for_setting(entry.kind, &entry.options, entry.min, entry.max);
        match validate_value(&rule, &change.value) {
            Ok(value) => results.push(apply_one(resources, req, entry, value)?),
            Err(message) => results.push(rejected(&change.key, entry.value.clone(), message)),
        }
    }

    let reread = read_entries(resources, req.category, None)?;
    for result in results.iter_mut().filter(|r| r.message.is_empty()) {
        if let Some(entry) = reread.entries.iter().find(|e| e.key == result.key) {
            result.ok = setting_matches(entry, &result.after);
            result.after = entry.value.clone();
            if !result.ok {
                result.message = "value read back differs from the requested value".to_string();
            }
        }
    }
    if uses_display(req.category) && req.apply {
        close(resources, req.category, true);
    }
    Ok(SettingsSetResponse {
        ok: results.iter().all(|r| r.ok),
        results,
    })
}

/// Writes one validated value; `after` temporarily holds the requested value for verification.
fn apply_one(
    resources: &WorldResources,
    req: &SettingsSetRequest,
    entry: &SettingEntry,
    value: Value,
) -> Result<SettingSetResult, ProtocolError> {
    let raw = resources.bridge_rpc.call_sqf(
        "settings_apply",
        args(json!({
            "category": req.category,
            "key": entry.key,
            "value": value,
            "cba_source": req.cba_source,
        })),
        Duration::from_secs(10),
    )?;
    if !raw.get("ok").and_then(Value::as_bool).unwrap_or(false) {
        let message = raw
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("setting could not be written")
            .to_string();
        return Ok(rejected(&entry.key, entry.value.clone(), message));
    }
    if raw
        .get("needs_commit")
        .and_then(Value::as_bool)
        .unwrap_or(false)
        && let Err(err) = resources.window_input.send_key(VK_RIGHT)
    {
        return Ok(rejected(
            &entry.key,
            entry.value.clone(),
            format!("slider commit key could not be sent: {err}"),
        ));
    }
    Ok(SettingSetResult {
        key: entry.key.clone(),
        ok: false,
        before: entry.value.clone(),
        after: value,
        message: String::new(),
    })
}

/// Compares a re-read entry with the requested value; sliders allow 0.1 % of their range.
fn setting_matches(entry: &SettingEntry, requested: &Value) -> bool {
    match (entry.kind, entry.value.as_f64(), requested.as_f64()) {
        (SettingKind::Slider, Some(actual), Some(wanted)) => {
            let span = entry.max.unwrap_or(1.0) - entry.min.unwrap_or(0.0);
            (actual - wanted).abs() <= (span.abs() * 1e-3).max(1e-6)
        }
        _ => values_equal(&entry.value, requested),
    }
}

fn rejected(key: &str, before: Value, message: String) -> SettingSetResult {
    SettingSetResult {
        key: key.to_string(),
        ok: false,
        before: before.clone(),
        after: before,
        message,
    }
}

fn unavailable(category: SettingsCategory, message: String) -> SettingsGetResponse {
    SettingsGetResponse {
        category,
        available: false,
        message,
        entries: Vec::new(),
        display: None,
    }
}
