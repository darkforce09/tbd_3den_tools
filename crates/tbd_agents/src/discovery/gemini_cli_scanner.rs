//! Computer-wide Gemini CLI session scanner (`~/.gemini/tmp/*/chats/*.json`).

use crate::acp::wire_mapping::parse_iso8601_epoch_s;
use crate::discovery::scanner_registry::{file_fingerprint_and_mtime, snippet_title};
use crate::state::DiscoveredSessionRecord;
use serde_json::Value;
use std::path::{Path, PathBuf};
use tbd_protocol::messages::agent_sessions::SessionSourceKind;
use tbd_storage::LogFingerprintCache;

/// Scans `~/.gemini/tmp/*/chats/` for saved Gemini CLI JSON chat logs.
pub fn scan_gemini_sessions(
    gemini_tmp_dir: &Path,
    cache: Option<&LogFingerprintCache>,
) -> Vec<DiscoveredSessionRecord> {
    let Ok(project_dirs) = std::fs::read_dir(gemini_tmp_dir) else {
        return Vec::new();
    };

    let mut files: Vec<(PathBuf, String, String, Option<i64>)> = Vec::new();
    for entry in project_dirs.flatten() {
        let chats_dir = entry.path().join("chats");
        let Ok(chat_entries) = std::fs::read_dir(&chats_dir) else {
            continue;
        };
        for chat in chat_entries.flatten() {
            let path = chat.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") || !path.is_file() {
                continue;
            }
            if let Some((fp, mtime_s)) = file_fingerprint_and_mtime(&path) {
                let cache_key = format!("gemini_cli:{}", path.display());
                files.push((path, cache_key, fp, mtime_s));
            }
        }
    }

    let lookup_keys: Vec<(String, String)> = files
        .iter()
        .map(|(_, k, fp, _)| (k.clone(), fp.clone()))
        .collect();
    let cached_hits = cache
        .and_then(|c| c.get_matching(&lookup_keys).ok())
        .unwrap_or_default();

    let mut records = Vec::with_capacity(files.len());
    let mut to_store: Vec<(String, String, String)> = Vec::new();

    for (path, cache_key, fp, mtime_s) in files {
        if let Some(json_str) = cached_hits.get(&cache_key)
            && let Ok(rec) = serde_json::from_str::<DiscoveredSessionRecord>(json_str)
        {
            records.push(rec);
            continue;
        }
        if let Some(rec) = parse_gemini_chat_file(&path, mtime_s) {
            if let Ok(serialized) = serde_json::to_string(&rec) {
                to_store.push((cache_key, fp, serialized));
            }
            records.push(rec);
        }
    }

    if let Some(c) = cache
        && !to_store.is_empty()
    {
        let _ = c.put_batch(&to_store);
    }

    records
}

fn parse_gemini_chat_file(path: &Path, mtime_s: Option<i64>) -> Option<DiscoveredSessionRecord> {
    let raw = std::fs::read_to_string(path).ok()?;
    let val: Value = serde_json::from_str(&raw).ok()?;
    let fallback_id = path.file_stem()?.to_string_lossy().into_owned();
    let sid = val
        .get("sessionId")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or(fallback_id);

    let cwd = val
        .get("cwd")
        .or_else(|| val.get("workspaceRoot"))
        .and_then(Value::as_str)
        .map(str::to_string);
    let started = val
        .get("startTime")
        .and_then(Value::as_str)
        .and_then(parse_iso8601_epoch_s)
        .or(mtime_s);
    let updated = val
        .get("lastUpdated")
        .and_then(Value::as_str)
        .and_then(parse_iso8601_epoch_s)
        .or(mtime_s);

    let messages = val.get("messages").and_then(Value::as_array);
    let turn_count = messages.map_or(0, Vec::len);
    let first_user = messages.and_then(|arr| {
        arr.iter().find_map(|m| {
            let role = m
                .get("type")
                .or_else(|| m.get("role"))
                .and_then(Value::as_str)?;
            if role == "user" {
                let content = m.get("content").and_then(Value::as_str)?;
                let snip = snippet_title(content, 96);
                (!snip.is_empty()).then_some(snip)
            } else {
                None
            }
        })
    });

    Some(DiscoveredSessionRecord {
        provider: "gemini_cli".to_string(),
        session_id: sid.clone(),
        title: first_user.unwrap_or_else(|| {
            format!("Gemini session {}", sid.chars().take(8).collect::<String>())
        }),
        cwd,
        started_at_epoch_s: started,
        updated_at_epoch_s: updated,
        turn_count,
        resumable: true,
        source: SessionSourceKind::LocalLog,
        log_path: Some(path.to_path_buf()),
    })
}
