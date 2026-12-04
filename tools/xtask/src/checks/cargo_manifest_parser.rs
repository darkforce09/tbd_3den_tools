//! Minimal zero-dependency `Cargo.toml` parser extracting workspace members,
//! package names, `[package.metadata.workspace_contract].role`, and dependencies.

use std::fs;
use std::path::{Path, PathBuf};

/// Parsed metadata for one Cargo workspace member.
#[derive(Debug, Clone)]
pub(crate) struct CrateManifest {
    pub(crate) rel_dir: String,
    pub(crate) abs_dir: PathBuf,
    pub(crate) package_name: String,
    pub(crate) role: Option<String>,
    pub(crate) uses_workspace_lints: bool,
    pub(crate) deps: Vec<String>,
}

/// Parses root `Cargo.toml` `workspace.members` and every member's `Cargo.toml`.
pub(crate) fn load_workspace_manifests(root: &Path) -> Result<Vec<CrateManifest>, String> {
    let root_toml = fs::read_to_string(root.join("Cargo.toml"))
        .map_err(|e| format!("failed to read root Cargo.toml: {e}"))?;
    let members = parse_workspace_members(&root_toml);
    if members.is_empty() {
        return Err("root Cargo.toml lists no [workspace].members".to_string());
    }

    let mut out = Vec::with_capacity(members.len());
    for rel_dir in members {
        let abs_dir = root.join(&rel_dir);
        let manifest_path = abs_dir.join("Cargo.toml");
        let text = fs::read_to_string(&manifest_path)
            .map_err(|e| format!("failed to read {}: {e}", manifest_path.display()))?;
        out.push(parse_member_manifest(rel_dir, abs_dir, &text));
    }
    Ok(out)
}

fn parse_workspace_members(toml: &str) -> Vec<String> {
    let mut members = Vec::new();
    let mut in_workspace = false;
    let mut in_members = false;
    for raw_line in toml.lines() {
        let line = strip_comment(raw_line).trim();
        if line.starts_with('[') && line.ends_with(']') {
            in_workspace = line == "[workspace]";
            in_members = false;
            continue;
        }
        if !in_workspace {
            continue;
        }
        if !in_members {
            if let Some(rest) = line.strip_prefix("members")
                && rest.trim_start().starts_with('=')
            {
                in_members = true;
                extract_quoted_strings(rest, &mut members);
                if rest.contains(']') {
                    in_members = false;
                }
            }
        } else {
            extract_quoted_strings(line, &mut members);
            if line.contains(']') {
                in_members = false;
            }
        }
    }
    members
}

fn parse_member_manifest(rel_dir: String, abs_dir: PathBuf, toml: &str) -> CrateManifest {
    let mut section = String::new();
    let mut package_name = String::new();
    let mut role = None;
    let mut uses_workspace_lints = false;
    let mut deps = Vec::new();

    for raw_line in toml.lines() {
        let line = strip_comment(raw_line).trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].trim().to_string();
            continue;
        }
        let Some((lhs, rhs)) = line.split_once('=') else {
            continue;
        };
        let key = lhs.trim();
        let val = rhs.trim();
        match section.as_str() {
            "package" if key == "name" => {
                package_name = unquote(val);
            }
            "package.metadata.workspace_contract" if key == "role" => {
                role = Some(unquote(val));
            }
            "lints" if key == "workspace" && val == "true" => {
                uses_workspace_lints = true;
            }
            "dependencies" | "dev-dependencies" | "build-dependencies" => {
                deps.push(key.to_string());
            }
            _ => {}
        }
    }

    CrateManifest {
        rel_dir,
        abs_dir,
        package_name,
        role,
        uses_workspace_lints,
        deps,
    }
}

fn strip_comment(line: &str) -> &str {
    let mut in_quotes = false;
    for (idx, ch) in line.char_indices() {
        if ch == '"' {
            in_quotes = !in_quotes;
        } else if ch == '#' && !in_quotes {
            return &line[..idx];
        }
    }
    line
}

fn unquote(val: &str) -> String {
    val.trim().trim_matches('"').to_string()
}

fn extract_quoted_strings(text: &str, out: &mut Vec<String>) {
    let mut chars = text.chars();
    while let Some(ch) = chars.next() {
        if ch == '"' {
            let mut item = String::new();
            for next in chars.by_ref() {
                if next == '"' {
                    break;
                }
                item.push(next);
            }
            if !item.is_empty() {
                out.push(item);
            }
        }
    }
}
