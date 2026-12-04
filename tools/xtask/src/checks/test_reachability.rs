//! Verifies that every `.rs` file inside `src/tests/` is declared in `src/tests/mod.rs`
//! so no unit test file is silently orphaned.

use crate::checks::cargo_manifest_parser::CrateManifest;
use crate::workspace_paths::rel_display;
use std::fs;
use std::path::Path;

pub(crate) fn check(root: &Path, manifests: &[CrateManifest], errors: &mut Vec<String>) {
    for m in manifests {
        let tests_dir = m.abs_dir.join("src").join("tests");
        if !tests_dir.is_dir() {
            continue;
        }
        let mod_rs = tests_dir.join("mod.rs");
        let Ok(mod_text) = fs::read_to_string(&mod_rs) else {
            errors.push(format!(
                "{}: src/tests/ directory is missing mod.rs",
                m.rel_dir
            ));
            continue;
        };

        let Ok(entries) = fs::read_dir(&tests_dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("rs") {
                continue;
            }
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            if stem == "mod" {
                continue;
            }
            let needle = format!("mod {stem};");
            if !mod_text.contains(&needle) {
                errors.push(format!(
                    "{}: test module '{stem}' is not declared in src/tests/mod.rs",
                    rel_display(root, &path)
                ));
            }
        }
    }
}
