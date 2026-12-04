//! Pure mapping between `agent_client_protocol::v1::schema` messages and `tbd_protocol` DTOs.

use crate::state::{AgentProviderKey, RemoteSessionRecord};
use agent_client_protocol::v1::schema as acp;
use serde_json::{Value, json};
use tbd_protocol::messages::agent_sessions::ProviderCapabilitiesDto;

/// Maps an ACP `InitializeResponse` into [`ProviderCapabilitiesDto`].
pub fn map_capabilities(resp: &acp::InitializeResponse) -> ProviderCapabilitiesDto {
    let caps = &resp.agent_capabilities;
    let sess = &caps.session_capabilities;
    ProviderCapabilitiesDto {
        list_sessions: sess.list.is_some(),
        load_session: caps.load_session,
        resume_session: sess.resume.is_some(),
        fork_session: sess.fork.is_some(),
        mcp_stdio: true,
    }
}

/// Maps ACP `SessionModeState` into `(available_mode_ids, current_mode_id)`.
pub fn map_modes(state: Option<acp::SessionModeState>) -> (Vec<String>, Option<String>) {
    match state {
        Some(st) => (
            st.available_modes
                .into_iter()
                .map(|m| m.id.0.to_string())
                .collect(),
            Some(st.current_mode_id.0.to_string()),
        ),
        None => (Vec::new(), None),
    }
}

/// Maps ACP `session/list` items into [`RemoteSessionRecord`]s.
pub fn map_remote_sessions(
    provider: AgentProviderKey,
    sessions: Vec<acp::SessionInfo>,
) -> Vec<RemoteSessionRecord> {
    sessions
        .into_iter()
        .map(|s| {
            let sid = s.session_id.0.to_string();
            let title = s
                .title
                .filter(|t| !t.trim().is_empty())
                .unwrap_or_else(|| sid.chars().take(12).collect());
            RemoteSessionRecord {
                provider,
                session_id: sid,
                title,
                cwd: Some(s.cwd.display().to_string()),
                updated_at_epoch_s: s.updated_at.as_deref().and_then(parse_iso8601_epoch_s),
            }
        })
        .collect()
}

/// Maps an ACP `StopReason` into an optional human-readable error/stop note (`None` for normal end).
pub fn map_stop_reason(reason: acp::StopReason) -> Option<String> {
    match reason {
        acp::StopReason::EndTurn => None,
        acp::StopReason::MaxTokens => Some("token_limit".to_string()),
        acp::StopReason::MaxTurnRequests => Some("turn_request_limit".to_string()),
        acp::StopReason::Refusal => Some("refusal".to_string()),
        acp::StopReason::Cancelled => Some("cancelled".to_string()),
        _ => Some("unknown".to_string()),
    }
}

/// Maps a JSON value into an ACP `SessionConfigOptionValue`.
pub fn map_config_value(value: Value) -> acp::SessionConfigOptionValue {
    match value {
        Value::Bool(b) => acp::SessionConfigOptionValue::Boolean { value: b },
        Value::String(s) => acp::SessionConfigOptionValue::ValueId {
            value: acp::SessionConfigValueId::new(s),
        },
        other => acp::SessionConfigOptionValue::ValueId {
            value: acp::SessionConfigValueId::new(other.to_string()),
        },
    }
}

/// Maps an inbound ACP `SessionUpdate` notification into `(event_kind, payload_json)`.
pub fn map_session_update(update: acp::SessionUpdate) -> Option<(&'static str, Value)> {
    match update {
        acp::SessionUpdate::AgentMessageChunk(chunk) => {
            let text = block_text(&chunk.content)?;
            Some(("assistant_delta", json!({ "text": text })))
        }
        acp::SessionUpdate::AgentThoughtChunk(chunk) => {
            let text = block_text(&chunk.content)?;
            Some(("thought_delta", json!({ "text": text })))
        }
        acp::SessionUpdate::UserMessageChunk(chunk) => {
            let text = block_text(&chunk.content)?;
            Some(("user_delta", json!({ "text": text })))
        }
        acp::SessionUpdate::ToolCall(call) => Some((
            "tool_call",
            json!({
                "tool_call_id": call.tool_call_id.0.as_ref(),
                "title": call.title,
                "status": format!("{:?}", call.status),
                "raw_input": call.raw_input,
            }),
        )),
        acp::SessionUpdate::ToolCallUpdate(upd) => Some((
            "tool_call_update",
            json!({
                "tool_call_id": upd.tool_call_id.0.as_ref(),
                "title": upd.fields.title,
                "status": upd.fields.status.map(|s| format!("{s:?}")),
            }),
        )),
        acp::SessionUpdate::CurrentModeUpdate(mode) => Some((
            "mode_changed",
            json!({ "mode_id": mode.current_mode_id.0.as_ref() }),
        )),
        acp::SessionUpdate::SessionInfoUpdate(info) => {
            let title = info.title.value().cloned()?;
            Some(("title_updated", json!({ "title": title })))
        }
        acp::SessionUpdate::Notice(notice) => Some((
            "notice",
            json!({
                "title": notice.title,
                "description": notice.description,
            }),
        )),
        _ => None,
    }
}

fn block_text(block: &acp::ContentBlock) -> Option<String> {
    match block {
        acp::ContentBlock::Text(t) => Some(t.text.clone()),
        acp::ContentBlock::ResourceLink(link) => Some(format!("@{}", link.name)),
        _ => None,
    }
}

/// Parses RFC-3339 / ISO-8601 UTC timestamps (`YYYY-MM-DDTHH:MM:SS...Z`) into Unix epoch seconds.
pub fn parse_iso8601_epoch_s(raw: &str) -> Option<i64> {
    let s = raw.trim();
    if s.len() < 19 {
        return None;
    }
    let bytes = s.as_bytes();
    if bytes.get(4) != Some(&b'-')
        || bytes.get(7) != Some(&b'-')
        || (bytes.get(10) != Some(&b'T') && bytes.get(10) != Some(&b' '))
        || bytes.get(13) != Some(&b':')
        || bytes.get(16) != Some(&b':')
    {
        return None;
    }
    let year: i64 = s.get(0..4)?.parse().ok()?;
    let month: i64 = s.get(5..7)?.parse().ok()?;
    let day: i64 = s.get(8..10)?.parse().ok()?;
    let hour: i64 = s.get(11..13)?.parse().ok()?;
    let min: i64 = s.get(14..16)?.parse().ok()?;
    let sec: i64 = s.get(17..19)?.parse().ok()?;
    let days = days_from_civil(year, month, day)?;
    Some(days * 86_400 + hour * 3_600 + min * 60 + sec)
}

fn days_from_civil(year: i64, month: i64, day: i64) -> Option<i64> {
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let y = year - i64::from(month <= 2);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = month + if month > 2 { -3 } else { 9 };
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}
