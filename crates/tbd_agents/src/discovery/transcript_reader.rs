//! On-demand transcript reader for discovered local Claude Code, Codex, and Gemini CLI logs.

use crate::acp::wire_mapping::parse_iso8601_epoch_s;
use crate::discovery::claude_code_scanner::extract_claude_message_text;
use crate::discovery::codex_scanner::extract_codex_message_text;
use crate::error::{AgentError, Result};
use crate::state::DiscoveredSessionRecord;
use serde_json::Value;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use tbd_protocol::messages::agent_sessions::{GetSessionTranscriptResponse, TranscriptEntryDto};

/// Reads up to `max_entries` (`1..=500`) conversation entries from `record`'s local log file.
pub fn read_session_transcript(
    record: &DiscoveredSessionRecord,
    live_session_id: Option<u32>,
    max_entries: usize,
) -> Result<GetSessionTranscriptResponse> {
    let cap = max_entries.clamp(1, 500);
    let Some(ref path) = record.log_path else {
        return Ok(GetSessionTranscriptResponse {
            session: record.to_dto(live_session_id),
            entries: Vec::new(),
        });
    };

    let entries = match record.provider.as_str() {
        "claude" => read_claude_transcript(path, cap)?,
        "codex" => read_codex_transcript(path, cap)?,
        "gemini_cli" => read_gemini_transcript(path, cap)?,
        _ => Vec::new(),
    };

    Ok(GetSessionTranscriptResponse {
        session: record.to_dto(live_session_id),
        entries,
    })
}

fn read_claude_transcript(path: &Path, cap: usize) -> Result<Vec<TranscriptEntryDto>> {
    let file = File::open(path)
        .map_err(|e| AgentError::Internal(format!("failed to read {}: {e}", path.display())))?;
    let mut out = Vec::new();
    for line in BufReader::new(file)
        .lines()
        .map_while(std::result::Result::ok)
    {
        if out.len() >= cap {
            break;
        }
        let Ok(val) = serde_json::from_str::<Value>(line.trim()) else {
            continue;
        };
        let kind = val.get("type").and_then(Value::as_str).unwrap_or("");
        if kind != "user" && kind != "assistant" {
            continue;
        }
        let Some(text) = extract_claude_message_text(&val) else {
            continue;
        };
        if text.trim().is_empty() {
            continue;
        }
        let ts = val
            .get("timestamp")
            .and_then(Value::as_str)
            .and_then(parse_iso8601_epoch_s);
        out.push(TranscriptEntryDto {
            role: kind.to_string(),
            text,
            timestamp_epoch_s: ts,
        });
    }
    Ok(out)
}

fn read_codex_transcript(path: &Path, cap: usize) -> Result<Vec<TranscriptEntryDto>> {
    let file = File::open(path)
        .map_err(|e| AgentError::Internal(format!("failed to read {}: {e}", path.display())))?;
    let mut out = Vec::new();
    for line in BufReader::new(file)
        .lines()
        .map_while(std::result::Result::ok)
    {
        if out.len() >= cap {
            break;
        }
        let Ok(val) = serde_json::from_str::<Value>(line.trim()) else {
            continue;
        };
        let ts = val
            .get("timestamp")
            .and_then(Value::as_str)
            .and_then(parse_iso8601_epoch_s);
        let entry_type = val.get("type").and_then(Value::as_str).unwrap_or("");

        if entry_type == "event_msg"
            && let Some(payload) = val.get("payload")
        {
            let ptype = payload.get("type").and_then(Value::as_str).unwrap_or("");
            let role = match ptype {
                "user_message" => "user",
                "agent_message" => "assistant",
                _ => continue,
            };
            if let Some(msg) = payload.get("message").and_then(Value::as_str)
                && !msg.trim().is_empty()
            {
                out.push(TranscriptEntryDto {
                    role: role.to_string(),
                    text: msg.to_string(),
                    timestamp_epoch_s: ts,
                });
            }
        } else if entry_type == "response_item"
            && let Some(payload) = val.get("payload")
            && payload.get("type").and_then(Value::as_str) == Some("message")
        {
            let role = payload.get("role").and_then(Value::as_str).unwrap_or("");
            if (role == "user" || role == "assistant")
                && let Some(text) = extract_codex_message_text(payload)
                && !text.trim().is_empty()
            {
                out.push(TranscriptEntryDto {
                    role: role.to_string(),
                    text,
                    timestamp_epoch_s: ts,
                });
            }
        }
    }
    Ok(out)
}

fn read_gemini_transcript(path: &Path, cap: usize) -> Result<Vec<TranscriptEntryDto>> {
    let raw = std::fs::read_to_string(path)
        .map_err(|e| AgentError::Internal(format!("failed to read {}: {e}", path.display())))?;
    let val: Value = serde_json::from_str(&raw)
        .map_err(|e| AgentError::Internal(format!("invalid JSON in {}: {e}", path.display())))?;
    let mut out = Vec::new();
    if let Some(arr) = val.get("messages").and_then(Value::as_array) {
        for m in arr.iter().take(cap) {
            let role = m
                .get("type")
                .or_else(|| m.get("role"))
                .and_then(Value::as_str)
                .unwrap_or("assistant");
            let Some(content) = m.get("content").and_then(Value::as_str) else {
                continue;
            };
            if content.trim().is_empty() {
                continue;
            }
            let ts = m
                .get("timestamp")
                .and_then(Value::as_str)
                .and_then(parse_iso8601_epoch_s);
            out.push(TranscriptEntryDto {
                role: if role == "user" {
                    "user".to_string()
                } else {
                    "assistant".to_string()
                },
                text: content.to_string(),
                timestamp_epoch_s: ts,
            });
        }
    }
    Ok(out)
}
