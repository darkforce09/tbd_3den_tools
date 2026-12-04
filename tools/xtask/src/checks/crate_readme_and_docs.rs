//! Verifies concise per-crate and zone `README.md` presence (`<= 80` lines),
//! boundary rules doc presence, and zero `.md` files inside any `src/` tree.

use crate::checks::cargo_manifest_parser::CrateManifest;
use crate::workspace_paths::{rel_display, walk_files};
use std::fs;
use std::path::Path;

const MAX_CRATE_README_LINES: usize = 80;

pub(crate) fn check(root: &Path, manifests: &[CrateManifest], errors: &mut Vec<String>) {
    for required in [
        "crates/README.md",
        "tools/README.md",
        "documentation/standards/crate_boundary_rules.md",
    ] {
        if !root.join(required).is_file() {
            errors.push(format!("missing required architecture doc '{required}'"));
        }
    }

    for m in manifests {
        let readme = m.abs_dir.join("README.md");
        if !readme.is_file() {
            errors.push(format!("{}: missing concise README.md", m.rel_dir));
        } else if let Ok(text) = fs::read_to_string(&readme) {
            let lines = text.lines().count();
            if lines > MAX_CRATE_README_LINES {
                errors.push(format!(
                    "{}/README.md has {lines} lines (limit {MAX_CRATE_README_LINES})",
                    m.rel_dir
                ));
            }
        }

        let src_dir = m.abs_dir.join("src");
        for file in walk_files(&src_dir) {
            if file.extension().and_then(|e| e.to_str()) == Some("md") {
                errors.push(format!(
                    "{}: markdown files are forbidden inside src/",
                    rel_display(root, &file)
                ));
            }
        }
    }
}
