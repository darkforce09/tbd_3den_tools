//! Enforces the SQF addon layout: `functions/` holds only known role folders, role folders hold
//! only `fnc_*.sqf` files, every function has exactly one matching `PREP_SUB(<role>,<name>)`
//! line (no bare `PREP`), and every function file stays within the line cap.

use crate::checks::sqf_source_scanner::{SqfAddon, load_addons};
use crate::workspace_paths::rel_display;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// Role folders any component may use.
const SHARED_ROLES: &[&str] = &[
    "state",
    "queries",
    "transforms",
    "effects",
    "systems",
    "handlers",
    "ui",
    "rpc",
];

/// Infrastructure role folders reserved for the `main` component.
const MAIN_ONLY_ROLES: &[&str] = &["ipc", "events", "scheduler"];

/// Maximum lines per SQF function file.
const MAX_FUNCTION_LINES: usize = 250;

pub(crate) fn check(root: &Path, errors: &mut Vec<String>) {
    let addons = load_addons(root);
    if addons.is_empty() {
        errors.push("addons/: no component with an XEH_PREP.hpp found".to_string());
    }
    for addon in &addons {
        check_folders(root, addon, errors);
        check_prep_parity(addon, errors);
        for f in &addon.functions {
            let count = f.text.lines().count();
            if count > MAX_FUNCTION_LINES {
                errors.push(format!(
                    "{}: {count} lines exceeds the SQF function limit of {MAX_FUNCTION_LINES} lines",
                    f.rel
                ));
            }
        }
    }
}

fn check_folders(root: &Path, addon: &SqfAddon, errors: &mut Vec<String>) {
    let functions_dir = addon.dir.join("functions");
    let Ok(entries) = fs::read_dir(&functions_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let rel = rel_display(root, &path);
        let name = entry.file_name().to_string_lossy().into_owned();
        if !path.is_dir() {
            errors.push(format!(
                "{rel}: loose file in functions/ (place it in a role folder)"
            ));
            continue;
        }
        let shared = SHARED_ROLES.contains(&name.as_str());
        let main_only = MAIN_ONLY_ROLES.contains(&name.as_str());
        if !shared && !main_only {
            errors.push(format!(
                "{rel}: unknown role folder (allowed: {}, main only: {})",
                SHARED_ROLES.join(", "),
                MAIN_ONLY_ROLES.join(", ")
            ));
        } else if main_only && addon.name != "main" {
            errors.push(format!("{rel}: role folder '{name}' is reserved for main"));
        }
        let Ok(files) = fs::read_dir(&path) else {
            continue;
        };
        for file in files.flatten() {
            let file_name = file.file_name().to_string_lossy().into_owned();
            let is_function = file.path().is_file()
                && file_name.starts_with("fnc_")
                && file_name.ends_with(".sqf");
            if !is_function {
                errors.push(format!(
                    "{}: role folders may only contain fnc_*.sqf files",
                    rel_display(root, &file.path())
                ));
            }
        }
    }
}

fn check_prep_parity(addon: &SqfAddon, errors: &mut Vec<String>) {
    let prep_file = format!("addons/{}/XEH_PREP.hpp", addon.name);
    for line in &addon.bare_prep_lines {
        errors.push(format!(
            "{prep_file}: '{line}' uses bare PREP; use PREP_SUB(<role>,<name>)"
        ));
    }
    let files: BTreeSet<(String, String)> = addon
        .functions
        .iter()
        .map(|f| (f.role.clone(), f.name.clone()))
        .collect();
    let mut seen = BTreeSet::new();
    for entry in &addon.prep {
        if !seen.insert(entry.clone()) {
            errors.push(format!(
                "{prep_file}: duplicate PREP_SUB({},{})",
                entry.0, entry.1
            ));
        }
        if !files.contains(entry) {
            errors.push(format!(
                "{prep_file}: PREP_SUB({},{}) has no functions/{}/fnc_{}.sqf",
                entry.0, entry.1, entry.0, entry.1
            ));
        }
    }
    for (role, name) in &files {
        if !seen.contains(&(role.clone(), name.clone())) {
            errors.push(format!(
                "addons/{}/functions/{role}/fnc_{name}.sqf: missing PREP_SUB({role},{name}) in {prep_file}",
                addon.name
            ));
        }
    }
}
