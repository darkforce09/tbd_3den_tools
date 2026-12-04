//! Pins the Rust -> SQF RPC contract: the method names passed to `call_sqf("...")` in
//! `crates/tbd_runtime/src` must equal the methods registered in
//! `addons/ai_bridge/functions/rpc/fnc_registerRpcMethods.sqf`, and every registered handler
//! must be a compiled `ai_bridge` function.

use crate::checks::sqf_source_scanner::{load_addons, strip_comments};
use crate::workspace_paths::{rel_display, walk_files};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

const RUNTIME_SRC: &str = "crates/tbd_runtime/src";
const RPC_TABLE: &str = "addons/ai_bridge/functions/rpc/fnc_registerRpcMethods.sqf";
const HANDLER_PREFIX: &str = "QFUNC(";

pub(crate) fn check(root: &Path, errors: &mut Vec<String>) {
    let rust_methods = rust_call_sqf_methods(root, errors);
    let Ok(table_text) = fs::read_to_string(root.join(RPC_TABLE)) else {
        errors.push(format!("{RPC_TABLE}: missing SQF RPC method table"));
        return;
    };
    let table = sqf_rpc_table(&strip_comments(&table_text, false));

    let compiled: BTreeSet<String> = load_addons(root)
        .into_iter()
        .filter(|a| a.name == "ai_bridge")
        .flat_map(|a| a.prep.into_iter().map(|(_, name)| name))
        .collect();

    let sqf_methods: BTreeSet<String> = table.iter().map(|(m, _)| m.clone()).collect();
    for method in rust_methods.difference(&sqf_methods) {
        errors.push(format!(
            "{RPC_TABLE}: Rust calls SQF RPC '{method}' but no handler is registered"
        ));
    }
    for method in sqf_methods.difference(&rust_methods) {
        errors.push(format!(
            "{RPC_TABLE}: SQF RPC '{method}' is never called from {RUNTIME_SRC} (dead handler)"
        ));
    }
    for (method, handler) in &table {
        if !compiled.contains(handler) {
            errors.push(format!(
                "{RPC_TABLE}: RPC '{method}' handler '{handler}' has no PREP_SUB entry in addons/ai_bridge/XEH_PREP.hpp"
            ));
        }
    }
}

fn rust_call_sqf_methods(root: &Path, errors: &mut Vec<String>) -> BTreeSet<String> {
    let mut methods = BTreeSet::new();
    for file in walk_files(&root.join(RUNTIME_SRC)) {
        if file.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let Ok(text) = fs::read_to_string(&file) else {
            continue;
        };
        let mut rest = text.as_str();
        while let Some(pos) = rest.find("call_sqf(") {
            let is_definition = rest[..pos].trim_end().ends_with("fn");
            rest = &rest[pos + "call_sqf(".len()..];
            if is_definition {
                continue;
            }
            match rest.trim_start().strip_prefix('"') {
                Some(lit) => match lit.split_once('"') {
                    Some((method, _)) => {
                        methods.insert(method.to_string());
                    }
                    None => break,
                },
                None => errors.push(format!(
                    "{}: call_sqf must take a string literal method name so the SQF RPC contract stays checkable",
                    rel_display(root, &file)
                )),
            }
        }
    }
    methods
}

/// Parses `["method", QFUNC(handler)]` rows into `(method, handler)` pairs.
fn sqf_rpc_table(code: &str) -> Vec<(String, String)> {
    let mut rows = Vec::new();
    for line in code.lines().map(str::trim) {
        let Some(row) = line.strip_prefix("[\"") else {
            continue;
        };
        let Some((method, rest)) = row.split_once('"') else {
            continue;
        };
        let Some(handler) = rest
            .split_once(HANDLER_PREFIX)
            .and_then(|(_, h)| h.split_once(')'))
            .map(|(h, _)| h.trim())
        else {
            continue;
        };
        rows.push((method.to_string(), handler.to_string()));
    }
    rows
}
