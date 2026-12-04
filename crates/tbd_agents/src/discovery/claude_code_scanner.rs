//! Computer-wide Claude Code session scanner (`~/.claude/projects/*/*.jsonl`).

use crate::acp::wire_mapping::parse_iso8601_epoch_s;
use crate::discovery::scanner_registry::{file_fingerprint_and_mtime, snippet_title};
use crate::state::DiscoveredSessionRecord;
use serde_json::Value;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use tbd_protocol::messages::agent_sessions::SessionSourceKind;
use tbd_storage::LogFingerprintCache;

/// Scans all project folders under `projects_dir` (`~/.claude/projects`) for Claude Code sessions.
pub fn scan_claude_projects(
    projects_dir: &Path,
    cache: Option<&LogFingerprintCache>,
) -> Vec<DiscoveredSessionRecord> {
    let Ok(project_dirs) = std::fs::read_dir(projects_dir) else {
        return Vec::new();
    };

    let mut files: Vec<(PathBuf, String, String, Option<i64>)> = Vec::new();
    for proj in project_dirs.flatten() {
        let dir = proj.path();
        if !dir.is_dir() {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("jsonl") || !path.is_file() {
                continue;
            }
            if let Some((fp, mtime_s)) = file_fingerprint_and_mtime(&path) {
                let cache_key = format!("claude:{}", path.display());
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
        if let Some(rec) = parse_claude_session_file(&path, mtime_s) {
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

fn parse_claude_session_file(path: &Path, mtime_s: Option<i64>) -> Option<DiscoveredSessionRecord> {
    let file = File::open(path).ok()?;
    let reader = BufReader::new(file);

    let fallback_id = path.file_stem()?.to_string_lossy().into_owned();
    let mut session_id: Option<String> = None;
    let mut cwd: Option<String> = None;
    let mut title: Option<String> = None;
    let mut started_at: Option<i64> = None;
    let mut updated_at: Option<i64> = None;
    let mut turn_count: usize = 0;

    for line in reader.lines().map_while(std::result::Result::ok) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(val) = serde_json::from_str::<Value>(trimmed) else {
            continue;
        };
        if session_id.is_none()
            && let Some(sid) = val.get("sessionId").and_then(Value::as_str)
            && !sid.is_empty()
        {
            session_id = Some(sid.to_string());
        }
        if cwd.is_none()
            && let Some(dir) = val.get("cwd").and_then(Value::as_str)
            && !dir.is_empty()
        {
            cwd = Some(dir.to_string());
        }
        if let Some(ts) = val
            .get("timestamp")
            .and_then(Value::as_str)
            .and_then(parse_iso8601_epoch_s)
        {
            started_at = Some(started_at.map_or(ts, |prev| prev.min(ts)));
            updated_at = Some(updated_at.map_or(ts, |prev| prev.max(ts)));
        }

        let kind = val.get("type").and_then(Value::as_str).unwrap_or("");
        if kind == "user" || kind == "assistant" {
            turn_count += 1;
            if kind == "user"
                && title.is_none()
                && let Some(text) = extract_claude_message_text(&val)
            {
                let s = snippet_title(&text, 96);
                if !s.is_empty() {
                    title = Some(s);
                }
            }
        }
    }

    let sid = session_id.unwrap_or(fallback_id);
    let final_title = title
        .unwrap_or_else(|| format!("Claude session {}", sid.chars().take(8).collect::<String>()));
    Some(DiscoveredSessionRecord {
        provider: "claude".to_string(),
        session_id: sid,
        title: final_title,
        cwd,
        started_at_epoch_s: started_at.or(mtime_s),
        updated_at_epoch_s: updated_at.or(mtime_s),
        turn_count,
        resumable: true,
        source: SessionSourceKind::LocalLog,
        log_path: Some(path.to_path_buf()),
    })
}

/// Extracts plain text from a Claude Code JSONL entry's `message.content` field.
pub(crate) fn extract_claude_message_text(val: &Value) -> Option<String> {
    let content = val.get("message").and_then(|m| m.get("content"))?;
    if let Some(s) = content.as_str() {
        return Some(s.to_string());
    }
    if let Some(arr) = content.as_array() {
        let mut buf = String::new();
        for item in arr {
            if let Some(text) = item.get("text").and_then(Value::as_str) {
                if !buf.is_empty() {
                    buf.push('\n');
                }
                buf.push_str(text);
            }
        }
        if !buf.is_empty() {
            return Some(buf);
        }
    }
    None
}
