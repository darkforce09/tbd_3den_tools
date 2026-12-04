//! Workspace root discovery and recursive file-tree traversal helpers.

use std::fs;
use std::path::{Path, PathBuf};

/// Returns the repository root containing the workspace `Cargo.toml`.
pub(crate) fn repo_root() -> Result<PathBuf, String> {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root = manifest_dir
        .parent()
        .and_then(Path::parent)
        .ok_or_else(|| "could not locate workspace root from xtask manifest dir".to_string())?;
    if !root.join("Cargo.toml").is_file() {
        return Err(format!("expected Cargo.toml at {}", root.display()));
    }
    Ok(root.to_path_buf())
}

/// Collects all files under `dir` recursively, sorted deterministically by path.
pub(crate) fn walk_files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    walk_files_rec(dir, &mut out);
    out.sort();
    out
}

fn walk_files_rec(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk_files_rec(&path, out);
        } else if path.is_file() {
            out.push(path);
        }
    }
}

/// Formats `path` relative to `root` with forward slashes for diagnostic output.
pub(crate) fn rel_display(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}
