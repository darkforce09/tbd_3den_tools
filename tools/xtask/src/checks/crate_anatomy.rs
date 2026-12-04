//! Checks crate naming identity, `[package.metadata.workspace_contract].role`,
//! and workspace-wide `unsafe` containment strictly to `tbd_extension`.

use crate::checks::cargo_manifest_parser::CrateManifest;
use crate::workspace_paths::{rel_display, walk_files};
use std::fs;
use std::path::Path;

const VALID_ROLES: &[&str] = &[
    "contract",
    "storage",
    "domain",
    "agents",
    "runtime",
    "ffi",
    "cli",
    "repo-tool",
];

pub(crate) fn check(root: &Path, manifests: &[CrateManifest], errors: &mut Vec<String>) {
    for m in manifests {
        let folder = m
            .abs_dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if m.package_name != folder {
            errors.push(format!(
                "{}: folder name '{}' != [package].name '{}'",
                m.rel_dir, folder, m.package_name
            ));
        }

        match m.role.as_deref() {
            None => errors.push(format!(
                "{}: missing [package.metadata.workspace_contract] role",
                m.rel_dir
            )),
            Some(r) if !VALID_ROLES.contains(&r) => errors.push(format!(
                "{}: unknown workspace_contract role '{r}'",
                m.rel_dir
            )),
            Some(_) => {}
        }

        let is_ffi = m.role.as_deref() == Some("ffi");
        if !is_ffi && !m.uses_workspace_lints {
            errors.push(format!(
                "{}: non-FFI crate must declare `[lints] workspace = true`",
                m.rel_dir
            ));
        }

        if !is_ffi {
            let src_dir = m.abs_dir.join("src");
            for file in walk_files(&src_dir) {
                if file.extension().and_then(|e| e.to_str()) != Some("rs") {
                    continue;
                }
                if let Ok(text) = fs::read_to_string(&file)
                    && contains_unsafe_code(&text)
                {
                    errors.push(format!(
                        "{}: unsafe code is forbidden outside role = \"ffi\"",
                        rel_display(root, &file)
                    ));
                }
            }
        }
    }
}

fn contains_unsafe_code(text: &str) -> bool {
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("//")
            || trimmed.starts_with("#![forbid(unsafe_code)]")
            || trimmed.contains('"')
        {
            continue;
        }
        if trimmed.contains("unsafe {")
            || trimmed.contains("unsafe fn ")
            || trimmed.contains("unsafe impl ")
            || trimmed.contains("unsafe trait ")
        {
            return true;
        }
    }
    false
}
