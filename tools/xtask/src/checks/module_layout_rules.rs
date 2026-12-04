//! Enforces strict branch-vs-leaf folder layout inside `src/` subdirectories and
//! forbids generic non-descriptive filenames.

use crate::checks::cargo_manifest_parser::CrateManifest;
use crate::workspace_paths::rel_display;
use std::fs;
use std::path::Path;

const BANNED_FILENAMES: &[&str] = &[
    "types.rs",
    "handler.rs",
    "handlers.rs",
    "state.rs",
    "store.rs",
    "utils.rs",
    "helpers.rs",
    "common.rs",
    "misc.rs",
];

pub(crate) fn check(root: &Path, manifests: &[CrateManifest], errors: &mut Vec<String>) {
    for m in manifests {
        let src_dir = m.abs_dir.join("src");
        if src_dir.is_dir() {
            check_dir(root, &src_dir, true, errors);
        }
    }
}

fn check_dir(root: &Path, dir: &Path, is_src_root: bool, errors: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    let mut subdirs = Vec::new();
    let mut rs_files = Vec::new();

    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            subdirs.push(path);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            if BANNED_FILENAMES.contains(&name.as_str()) {
                errors.push(format!(
                    "{}: generic filename '{name}' is forbidden — use a self-describing domain name",
                    rel_display(root, &path)
                ));
            }
            rs_files.push((name, path));
        }
    }

    if !is_src_root && !subdirs.is_empty() {
        for (name, path) in &rs_files {
            if name != "mod.rs" {
                errors.push(format!(
                    "{}: branch folder contains child subdirectories and may only contain mod.rs (no loose sibling files)",
                    rel_display(root, path)
                ));
            }
        }
    }

    subdirs.sort();
    for sub in subdirs {
        check_dir(root, &sub, false, errors);
    }
}
