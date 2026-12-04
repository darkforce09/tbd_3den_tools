//! Unified computer-wide session index: merges local on-disk logs with ACP remote sessions,
//! deduplicates by `(provider, session_id)`, filters by optional scope/provider/cwd/query,
//! and sorts newest first.

use crate::discovery::acp_remote_sessions::remote_to_discovered;
use crate::discovery::scanner_registry::scan_all_local_sessions;
use crate::state::{AgentProviderKey, DiscoveredSessionRecord, RemoteSessionRecord};
use std::collections::HashMap;
use std::path::Path;
use std::str::FromStr;
use tbd_protocol::messages::agent_sessions::{
    DiscoveredSessionDto, ListAgentSessionsRequest, ListAgentSessionsResponse,
    SessionDiscoveryScope, SessionSourceKind,
};
use tbd_storage::LogFingerprintCache;

/// Scans local logs (when enabled), merges ACP remote sessions (when enabled), and evaluates `req`.
pub fn query_sessions(
    home: Option<&Path>,
    workspace_root: &Path,
    remote_sessions: &[RemoteSessionRecord],
    active_live_map: &HashMap<(String, String), u32>,
    cache: Option<&LogFingerprintCache>,
    req: &ListAgentSessionsRequest,
) -> (ListAgentSessionsResponse, Vec<DiscoveredSessionRecord>) {
    let provider_filter = req
        .provider
        .as_deref()
        .and_then(|p| AgentProviderKey::from_str(p).ok());

    let local = if req.include_local_logs {
        home.map(|h| scan_all_local_sessions(h, provider_filter, cache))
            .unwrap_or_default()
    } else {
        Vec::new()
    };

    let remote = if req.include_acp_remote {
        remote_to_discovered(remote_sessions)
    } else {
        Vec::new()
    };

    let merged = merge_records(local, remote);
    let response = merge_and_filter_sessions(&merged, workspace_root, active_live_map, req);
    (response, merged)
}

/// Filters, sorts newest first, and paginates a slice of merged [`DiscoveredSessionRecord`]s.
pub fn merge_and_filter_sessions(
    records: &[DiscoveredSessionRecord],
    workspace_root: &Path,
    active_live_map: &HashMap<(String, String), u32>,
    req: &ListAgentSessionsRequest,
) -> ListAgentSessionsResponse {
    let canonical_ws = normalize_path_str(&workspace_root.display().to_string());
    let provider_norm = req.provider.as_deref().map(|p| {
        AgentProviderKey::from_str(p)
            .map(|k| k.as_str().to_string())
            .unwrap_or_else(|_| p.trim().to_ascii_lowercase())
    });
    let cwd_norm = req.cwd_filter.as_deref().map(normalize_path_str);
    let query_low = req
        .query
        .as_deref()
        .map(|q| q.trim().to_ascii_lowercase())
        .filter(|q| !q.is_empty());

    let mut matched: Vec<&DiscoveredSessionRecord> = records
        .iter()
        .filter(|rec| {
            if let Some(ref p) = provider_norm
                && rec.provider != *p
            {
                return false;
            }
            if req.scope == SessionDiscoveryScope::Workspace {
                let Some(ref dir) = rec.cwd else {
                    return false;
                };
                if !normalize_path_str(dir).starts_with(&canonical_ws) {
                    return false;
                }
            }
            if let Some(ref cf) = cwd_norm {
                let Some(ref dir) = rec.cwd else {
                    return false;
                };
                if !normalize_path_str(dir).contains(cf) {
                    return false;
                }
            }
            if let Some(ref q) = query_low {
                let in_title = rec.title.to_ascii_lowercase().contains(q);
                let in_id = rec.session_id.to_ascii_lowercase().contains(q);
                let in_cwd = rec
                    .cwd
                    .as_deref()
                    .is_some_and(|c| c.to_ascii_lowercase().contains(q));
                if !in_title && !in_id && !in_cwd {
                    return false;
                }
            }
            true
        })
        .collect();

    // Sort strictly newest first by updated_at_epoch_s DESC, started_at_epoch_s DESC, session_id ASC.
    matched.sort_by(|a, b| {
        let a_upd = a.updated_at_epoch_s.unwrap_or(i64::MIN);
        let b_upd = b.updated_at_epoch_s.unwrap_or(i64::MIN);
        b_upd
            .cmp(&a_upd)
            .then_with(|| {
                b.started_at_epoch_s
                    .unwrap_or(i64::MIN)
                    .cmp(&a.started_at_epoch_s.unwrap_or(i64::MIN))
            })
            .then_with(|| a.session_id.cmp(&b.session_id))
    });

    let total_matched = matched.len();
    let limit = req.limit.clamp(1, 500);
    let sessions: Vec<DiscoveredSessionDto> = matched
        .into_iter()
        .skip(req.offset)
        .take(limit)
        .map(|rec| {
            let live_id = active_live_map
                .get(&(rec.provider.clone(), rec.session_id.clone()))
                .copied();
            rec.to_dto(live_id)
        })
        .collect();

    ListAgentSessionsResponse {
        total_matched,
        sessions,
    }
}

fn merge_records(
    local: Vec<DiscoveredSessionRecord>,
    remote: Vec<DiscoveredSessionRecord>,
) -> Vec<DiscoveredSessionRecord> {
    let mut by_key: HashMap<(String, String), DiscoveredSessionRecord> = HashMap::new();
    for rec in local {
        by_key.insert((rec.provider.clone(), rec.session_id.clone()), rec);
    }
    for rem in remote {
        let key = (rem.provider.clone(), rem.session_id.clone());
        match by_key.get_mut(&key) {
            Some(existing) => {
                existing.source = SessionSourceKind::Both;
                existing.resumable = true;
                if existing.cwd.is_none() {
                    existing.cwd = rem.cwd;
                }
                if let Some(rem_ts) = rem.updated_at_epoch_s {
                    existing.updated_at_epoch_s = Some(
                        existing
                            .updated_at_epoch_s
                            .map_or(rem_ts, |prev| prev.max(rem_ts)),
                    );
                }
            }
            None => {
                by_key.insert(key, rem);
            }
        }
    }
    by_key.into_values().collect()
}

fn normalize_path_str(raw: &str) -> String {
    raw.trim().replace('\\', "/").to_ascii_lowercase()
}
