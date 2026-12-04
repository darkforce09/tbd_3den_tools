//! Enforces strict per-file length caps (`<= 500` production lines, `<= 1,000` test lines).

use crate::checks::cargo_manifest_parser::CrateManifest;
use crate::workspace_paths::{rel_display, walk_files};
use std::fs;
use std::path::Path;

const MAX_PROD_LINES: usize = 500;
const MAX_TEST_LINES: usize = 1_000;

pub(crate) fn check(root: &Path, manifests: &[CrateManifest], errors: &mut Vec<String>) {
    for m in manifests {
        let src_dir = m.abs_dir.join("src");
        for file in walk_files(&src_dir) {
            if file.extension().and_then(|e| e.to_str()) != Some("rs") {
                continue;
            }
            let Ok(text) = fs::read_to_string(&file) else {
                continue;
            };
            let rel = rel_display(root, &file);
            let is_test = rel.contains("/src/tests/") || rel.ends_with("/src/tests.rs");
            let limit = if is_test {
                MAX_TEST_LINES
            } else {
                MAX_PROD_LINES
            };
            let count = text.lines().count();
            if count > limit {
                errors.push(format!(
                    "{rel}: {count} lines exceeds limit of {limit} lines"
                ));
            }
        }
    }
}
