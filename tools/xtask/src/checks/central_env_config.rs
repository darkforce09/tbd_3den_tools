//! Enforces centralized environment variable reads (production `std::env::var` / `var_os`
//! is allowed ONLY in explicitly allowlisted `env_config.rs` modules).

use crate::checks::cargo_manifest_parser::CrateManifest;
use crate::workspace_paths::{rel_display, walk_files};
use std::fs;
use std::path::Path;

const ALLOWED_ENV_MODULES: &[&str] = &[
    "crates/tbd_runtime/src/resources/env_config.rs",
    "crates/tbd_mcp/src/cli/env_config.rs",
];

pub(crate) fn check(root: &Path, manifests: &[CrateManifest], errors: &mut Vec<String>) {
    for m in manifests {
        if m.role.as_deref() == Some("repo-tool") {
            continue;
        }
        let src_dir = m.abs_dir.join("src");
        for file in walk_files(&src_dir) {
            if file.extension().and_then(|e| e.to_str()) != Some("rs") {
                continue;
            }
            let rel = rel_display(root, &file);
            if rel.contains("/src/tests/")
                || rel.ends_with("/src/tests.rs")
                || ALLOWED_ENV_MODULES.contains(&rel.as_str())
            {
                continue;
            }
            let Ok(text) = fs::read_to_string(&file) else {
                continue;
            };
            for (idx, line) in text.lines().enumerate() {
                let trimmed = line.trim();
                if trimmed.starts_with("//") {
                    continue;
                }
                if trimmed.contains("std::env::var(")
                    || trimmed.contains("std::env::var_os(")
                    || trimmed.contains("env::var(")
                    || trimmed.contains("env::var_os(")
                {
                    errors.push(format!(
                        "{rel}:{}: direct environment variable lookup outside central env_config module",
                        idx + 1
                    ));
                }
            }
        }
    }
}
