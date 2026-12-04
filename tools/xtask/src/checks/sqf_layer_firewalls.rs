//! Enforces SQF role firewalls and state ownership:
//! - `callExtension` only in `main/functions/ipc/`;
//! - `transforms/` are pure (no engine, UI, namespace, state, or extension commands);
//! - `queries/` never mutate the editor, UI, extension, or component state (memo caches excepted);
//! - namespace writes and reads of the mod's own `GVAR` keys only in `state/fnc_initState.sqf`
//!   and `main` infrastructure; no direct `GVAR(x) =` assignments;
//! - every `STATE`/`CACHE` key is declared in the component's `fnc_initState.sqf` header;
//! - `EFUNC(x, ...)` only towards components listed in `requiredAddons[]` (one-way addon DAG).

use crate::checks::sqf_source_scanner::{
    SqfAddon, SqfFunction, command_tokens, declared_state_keys, leading_string_literal,
    load_addons, squash_whitespace, strip_func_macros,
};
use std::collections::BTreeSet;
use std::path::Path;

const NAMESPACES: &[&str] = &[
    "uinamespace",
    "missionnamespace",
    "profilenamespace",
    "localnamespace",
];

const TRANSFORM_BANNED_PREFIXES: &[&str] = &["ctrl", "tv", "lb", "draw", "display"];
const TRANSFORM_BANNED: &[&str] = &[
    "callextension",
    "finddisplay",
    "setvariable",
    "getvariable",
    "uinamespace",
    "missionnamespace",
    "profilenamespace",
    "localnamespace",
    "state",
    "cache",
    "cache_set",
    "getterrainheightasl",
    "getposasl",
    "getposatl",
    "surfacenormal",
    "surfacetype",
    "lineintersectssurfaces",
    "checkvisibility",
    "nearestterrainobjects",
    "nearestobjects",
    "nearroads",
    "configfile",
    "configclasses",
    "getmouseposition",
    "screentoworld",
    "copytoclipboard",
    "systemchat",
    "diag_ticktime",
];

const QUERY_BANNED_PREFIXES: &[&str] = &[
    "create3den",
    "set3den",
    "delete3den",
    "remove3den",
    "add3den",
    "draw",
    "ctrlset",
    "ctrladd",
    "tvadd",
    "tvset",
    "tvdelete",
    "tvclear",
];
const QUERY_BANNED: &[&str] = &[
    "collect3denhistory",
    "do3denaction",
    "move3dencamera",
    "copytoclipboard",
    "systemchat",
    "callextension",
    "createdialog",
    "createdisplay",
];

pub(crate) fn check(root: &Path, errors: &mut Vec<String>) {
    for addon in &load_addons(root) {
        for f in &addon.functions {
            check_commands(addon, f, errors);
            check_namespaces(addon, f, errors);
            check_dag(addon, f, errors);
        }
        check_state_keys(addon, errors);
    }
}

fn is_namespace_owner(addon: &SqfAddon, f: &SqfFunction) -> bool {
    (f.role == "state" && f.name == "initState")
        || (addon.name == "main"
            && matches!(f.role.as_str(), "ipc" | "events" | "scheduler" | "handlers"))
}

fn check_commands(addon: &SqfAddon, f: &SqfFunction, errors: &mut Vec<String>) {
    let tokens: BTreeSet<String> = command_tokens(&strip_func_macros(&f.code))
        .into_iter()
        .collect();
    let in_ipc = addon.name == "main" && f.role == "ipc";
    if tokens.contains("callextension") && !in_ipc {
        errors.push(format!(
            "{}: callExtension is only allowed in addons/main/functions/ipc/ (use EFUNC(main,callExtension))",
            f.rel
        ));
    }
    let banned: Vec<&String> = match f.role.as_str() {
        "transforms" => tokens
            .iter()
            .filter(|t| {
                t.contains("3den")
                    || TRANSFORM_BANNED.contains(&t.as_str())
                    || TRANSFORM_BANNED_PREFIXES.iter().any(|p| t.starts_with(p))
            })
            .collect(),
        "queries" => tokens
            .iter()
            .filter(|t| {
                QUERY_BANNED.contains(&t.as_str())
                    || QUERY_BANNED_PREFIXES.iter().any(|p| t.starts_with(p))
            })
            .collect(),
        _ => Vec::new(),
    };
    for token in banned {
        errors.push(format!(
            "{}: '{token}' is not allowed in {} (see documentation/standards/sqf_addon_rules.md)",
            f.rel, f.role
        ));
    }
    if f.role == "queries" {
        let squashed = squash_whitespace(&f.code);
        if squashed.contains("STATE set ") || squashed.contains("STATE deleteAt ") {
            errors.push(format!(
                "{}: queries must not write STATE (only CACHE/CACHE_SET memo caches)",
                f.rel
            ));
        }
    }
}

fn check_namespaces(addon: &SqfAddon, f: &SqfFunction, errors: &mut Vec<String>) {
    let lower = squash_whitespace(&f.code).to_ascii_lowercase();
    if !is_namespace_owner(addon, f) {
        for ns in NAMESPACES {
            if lower.contains(&format!("{ns} setvariable")) {
                errors.push(format!(
                    "{}: {ns} setVariable is only allowed in state/fnc_initState.sqf and main infrastructure (use STATE)",
                    f.rel
                ));
            }
            for key_macro in ["qgvar(", "[qgvar(", "qegvar(", "[qegvar("] {
                if lower.contains(&format!("{ns} getvariable {key_macro}")) {
                    errors.push(format!(
                        "{}: reading the mod's own {ns} keys is only allowed via STATE",
                        f.rel
                    ));
                }
            }
        }
    }
    for line in f.code.lines().map(str::trim) {
        let Some(rest) = line
            .strip_prefix("GVAR(")
            .or_else(|| line.strip_prefix("EGVAR("))
        else {
            continue;
        };
        let after = rest.split_once(')').map(|(_, a)| a.trim_start());
        if after.is_some_and(|a| a.starts_with('=') && !a.starts_with("==")) {
            errors.push(format!(
                "{}: direct GVAR assignment '{line}' (declare the value in fnc_initState and use STATE)",
                f.rel
            ));
        }
    }
}

fn check_dag(addon: &SqfAddon, f: &SqfFunction, errors: &mut Vec<String>) {
    let mut rest = f.code.as_str();
    while let Some(pos) = rest.find("EFUNC(") {
        rest = &rest[pos + "EFUNC(".len()..];
        let Some((target, _)) = rest.split_once(',') else {
            break;
        };
        let target = target.trim();
        if target != addon.name && !addon.required.iter().any(|r| r == target) {
            errors.push(format!(
                "{}: EFUNC({target},...) but '{target}' is not in {}'s requiredAddons[] (addon DAG)",
                f.rel, addon.name
            ));
        }
    }
}

fn check_state_keys(addon: &SqfAddon, errors: &mut Vec<String>) {
    let declared: BTreeSet<String> = addon
        .functions
        .iter()
        .find(|f| f.role == "state" && f.name == "initState")
        .map(|f| declared_state_keys(&f.text).into_iter().collect())
        .unwrap_or_default();
    for f in &addon.functions {
        for key in used_state_keys(&f.code_with_strings) {
            if !declared.contains(&key) {
                errors.push(format!(
                    "{}: state key \"{key}\" is not declared in addons/{}/functions/state/fnc_initState.sqf",
                    f.rel, addon.name
                ));
            }
        }
    }
}

fn used_state_keys(code: &str) -> Vec<String> {
    let mut keys = Vec::new();
    let bytes = code.as_bytes();
    let mut search = 0;
    while let Some(found) = code[search..].find("STATE") {
        let start = search + found;
        search = start + "STATE".len();
        let boundary_before = start == 0 || {
            let b = bytes[start - 1];
            !(b.is_ascii_alphanumeric() || b == b'_')
        };
        if !boundary_before {
            continue;
        }
        let rest = code[search..].trim_start();
        let op_len = rest
            .find(|c: char| !c.is_ascii_alphanumeric())
            .unwrap_or(rest.len());
        let op = &rest[..op_len];
        if matches!(op, "get" | "set" | "getOrDefault" | "deleteAt")
            && let Some(key) = leading_string_literal(&rest[op_len..])
        {
            keys.push(key);
        }
    }
    for macro_name in ["CACHE(", "CACHE_SET("] {
        let mut rest = code;
        while let Some(pos) = rest.find(macro_name) {
            rest = &rest[pos + macro_name.len()..];
            if let Some(key) = leading_string_literal(rest) {
                keys.push(key);
            }
        }
    }
    keys
}
