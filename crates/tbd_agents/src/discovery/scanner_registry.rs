//! Dispatches local session log scanners across all supported agent storage roots.

use crate::discovery::{claude_code_scanner, codex_scanner, gemini_cli_scanner};
use crate::state::{AgentProviderKey, DiscoveredSessionRecord};
use std::path::Path;
use std::time::UNIX_EPOCH;
use tbd_storage::LogFingerprintCache;

/// Scans local on-disk agent logs under `home` for all supported providers (or a single `provider_filter`).
pub fn scan_all_local_sessions(
    home: &Path,
    provider_filter: Option<AgentProviderKey>,
    cache: Option<&LogFingerprintCache>,
) -> Vec<DiscoveredSessionRecord> {
    let mut out = Vec::new();
    if provider_filter.is_none() || provider_filter == Some(AgentProviderKey::Claude) {
        out.extend(claude_code_scanner::scan_claude_projects(
            &home.join(".claude").join("projects"),
            cache,
        ));
    }
    if provider_filter.is_none() || provider_filter == Some(AgentProviderKey::Codex) {
        out.extend(codex_scanner::scan_codex_sessions(
            &home.join(".codex").join("sessions"),
            cache,
        ));
    }
    if provider_filter.is_none() || provider_filter == Some(AgentProviderKey::GeminiCli) {
        out.extend(gemini_cli_scanner::scan_gemini_sessions(
            &home.join(".gemini").join("tmp"),
            cache,
        ));
    }
    out
}

/// Computes a stable `(fingerprint_string, mtime_epoch_s)` from file metadata.
pub(crate) fn file_fingerprint_and_mtime(path: &Path) -> Option<(String, Option<i64>)> {
    let meta = std::fs::metadata(path).ok()?;
    let len = meta.len();
    let (mtime_ns, mtime_s) = match meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
    {
        Some(d) => (d.as_nanos(), Some(d.as_secs() as i64)),
        None => (0, None),
    };
    Some((format!("{len}:{mtime_ns}"), mtime_s))
}

/// Collapses whitespace and truncates a prompt string into a concise single-line title.
pub(crate) fn snippet_title(raw: &str, max_chars: usize) -> String {
    let mut out = String::new();
    let mut prev_ws = false;
    for ch in raw.trim().chars() {
        if ch.is_whitespace() {
            if !prev_ws {
                out.push(' ');
            }
            prev_ws = true;
        } else {
            out.push(ch);
            prev_ws = false;
        }
        if out.chars().count() >= max_chars {
            break;
        }
    }
    out.trim().to_string()
}
