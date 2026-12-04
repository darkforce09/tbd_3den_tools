//! Shared SQF/HEMTT source scanning for the SQF addon law suites: addon discovery,
//! comment/string stripping, identifier tokens, `PREP_SUB` lists, `requiredAddons`,
//! and the state schema declared in each component's `fnc_initState.sqf` header.

use crate::workspace_paths::rel_display;
use std::fs;
use std::path::{Path, PathBuf};

/// Mod prefix shared by every component (`tbd_3den_tools_<component>`).
const MOD_PREFIX: &str = "tbd_3den_tools_";

/// One SQF function file under `addons/<component>/functions/<role>/`.
pub(crate) struct SqfFunction {
    /// Repository-relative path with forward slashes.
    pub(crate) rel: String,
    /// Role folder name (`queries`, `effects`, ...).
    pub(crate) role: String,
    /// Function name without the `fnc_` prefix.
    pub(crate) name: String,
    /// Raw file text.
    pub(crate) text: String,
    /// Text with comments removed and string literals kept.
    pub(crate) code_with_strings: String,
    /// Text with comments removed and string literals emptied.
    pub(crate) code: String,
}

/// One HEMTT component under `addons/<name>/`.
pub(crate) struct SqfAddon {
    /// Component name (`main`, `cso`, ...).
    pub(crate) name: String,
    /// Absolute component directory.
    pub(crate) dir: PathBuf,
    /// Components listed in `requiredAddons[]` of the component's own `CfgPatches` class.
    pub(crate) required: Vec<String>,
    /// `(role, name)` pairs from `XEH_PREP.hpp` `PREP_SUB(role,name);` lines.
    pub(crate) prep: Vec<(String, String)>,
    /// Lines of `XEH_PREP.hpp` that use the bare `PREP(` macro.
    pub(crate) bare_prep_lines: Vec<String>,
    /// All function files found in role folders.
    pub(crate) functions: Vec<SqfFunction>,
}

/// Loads every component under `addons/` that has an `XEH_PREP.hpp`, sorted by name.
pub(crate) fn load_addons(root: &Path) -> Vec<SqfAddon> {
    let mut addons = Vec::new();
    let Ok(entries) = fs::read_dir(root.join("addons")) else {
        return addons;
    };
    let mut dirs: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    dirs.sort();
    for dir in dirs {
        let Ok(prep_text) = fs::read_to_string(dir.join("XEH_PREP.hpp")) else {
            continue;
        };
        let name = dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let config = fs::read_to_string(dir.join("config.cpp")).unwrap_or_default();
        let (prep, bare_prep_lines) = parse_prep(&prep_text);
        addons.push(SqfAddon {
            functions: load_functions(root, &dir),
            required: required_components(&config),
            name,
            dir,
            prep,
            bare_prep_lines,
        });
    }
    addons
}

fn load_functions(root: &Path, addon_dir: &Path) -> Vec<SqfFunction> {
    let mut out = Vec::new();
    let Ok(roles) = fs::read_dir(addon_dir.join("functions")) else {
        return out;
    };
    let mut role_dirs: Vec<PathBuf> = roles
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    role_dirs.sort();
    for role_dir in role_dirs {
        let role = role_dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let Ok(files) = fs::read_dir(&role_dir) else {
            continue;
        };
        let mut paths: Vec<PathBuf> = files.flatten().map(|e| e.path()).collect();
        paths.sort();
        for path in paths {
            let file_name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let Some(name) = file_name
                .strip_prefix("fnc_")
                .and_then(|n| n.strip_suffix(".sqf"))
            else {
                continue;
            };
            let Ok(text) = fs::read_to_string(&path) else {
                continue;
            };
            out.push(SqfFunction {
                rel: rel_display(root, &path),
                role: role.clone(),
                name: name.to_string(),
                code_with_strings: strip_comments(&text, false),
                code: strip_comments(&text, true),
                text,
            });
        }
    }
    out
}

fn parse_prep(text: &str) -> (Vec<(String, String)>, Vec<String>) {
    let mut prep = Vec::new();
    let mut bare = Vec::new();
    for line in text.lines().map(str::trim) {
        if let Some(args) = line
            .strip_prefix("PREP_SUB(")
            .and_then(|r| r.strip_suffix(");"))
        {
            if let Some((role, name)) = args.split_once(',') {
                prep.push((role.trim().to_string(), name.trim().to_string()));
            }
        } else if line.starts_with("PREP(") {
            bare.push(line.to_string());
        }
    }
    (prep, bare)
}

fn required_components(config: &str) -> Vec<String> {
    let Some(start) = config.find("requiredAddons[]") else {
        return Vec::new();
    };
    let rest = &config[start..];
    let (Some(open), Some(close)) = (rest.find('{'), rest.find('}')) else {
        return Vec::new();
    };
    if close < open {
        return Vec::new();
    }
    rest[open + 1..close]
        .split(',')
        .filter_map(|s| s.trim().trim_matches('"').strip_prefix(MOD_PREFIX))
        .map(str::to_string)
        .collect()
}

/// Removes `//` and `/* */` comments; with `empty_strings`, also empties `"..."`/`'...'`
/// literals (SQF escapes a quote by doubling it).
pub(crate) fn strip_comments(text: &str, empty_strings: bool) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        if c == '/' && next == Some('/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
        } else if c == '/' && next == Some('*') {
            i += 2;
            while i < chars.len() && !(chars[i] == '*' && chars.get(i + 1) == Some(&'/')) {
                if chars[i] == '\n' {
                    out.push('\n');
                }
                i += 1;
            }
            i += 2;
        } else if c == '"' || c == '\'' {
            out.push(c);
            i += 1;
            while i < chars.len() {
                if chars[i] == c {
                    if chars.get(i + 1) == Some(&c) {
                        if !empty_strings {
                            out.push(c);
                            out.push(c);
                        }
                        i += 2;
                        continue;
                    }
                    break;
                }
                if !empty_strings || chars[i] == '\n' {
                    out.push(chars[i]);
                }
                i += 1;
            }
            out.push(c);
            i += 1;
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

/// Removes `FUNC(...)`-family macro invocations so function names are not mistaken for commands.
pub(crate) fn strip_func_macros(code: &str) -> String {
    let mut out = String::with_capacity(code.len());
    let mut rest = code;
    while let Some(pos) = rest.find("FUNC(") {
        let mut start = pos;
        while start > 0 && matches!(rest.as_bytes()[start - 1], b'Q' | b'E' | b'D') {
            start -= 1;
        }
        out.push_str(&rest[..start]);
        match rest[pos..].find(')') {
            Some(close) => rest = &rest[pos + close + 1..],
            None => {
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

/// Lowercased identifier tokens that are not local variables (`_name`).
pub(crate) fn command_tokens(code: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    for c in code.chars().chain(std::iter::once(' ')) {
        if c.is_ascii_alphanumeric() || c == '_' {
            current.push(c);
        } else if !current.is_empty() {
            let starts_alpha = current.starts_with(|ch: char| ch.is_ascii_alphabetic());
            if starts_alpha {
                tokens.push(current.to_ascii_lowercase());
            }
            current.clear();
        }
    }
    tokens
}

/// Collapses every whitespace run to a single space for multi-token pattern matching.
pub(crate) fn squash_whitespace(code: &str) -> String {
    code.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Keys listed under the `State keys:` and `Cache keys:` header blocks of an `fnc_initState.sqf`.
pub(crate) fn declared_state_keys(text: &str) -> Vec<String> {
    let mut keys = Vec::new();
    let mut in_block = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed == "State keys:" || trimmed == "Cache keys:" {
            in_block = true;
            continue;
        }
        if trimmed.ends_with(':') || trimmed.starts_with("Parameter(s)") || trimmed == "*/" {
            in_block = false;
        }
        if in_block && let Some(key) = trimmed.split_whitespace().next() {
            keys.push(key.to_string());
        }
    }
    keys
}

/// Reads the double-quoted string literal starting at `s` (after optional whitespace and `[`).
pub(crate) fn leading_string_literal(s: &str) -> Option<String> {
    let s = s.trim_start().strip_prefix('[').unwrap_or(s.trim_start());
    let s = s.trim_start().strip_prefix('"')?;
    s.find('"').map(|end| s[..end].to_string())
}
