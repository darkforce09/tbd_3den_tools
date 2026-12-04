//! Unit tests for computer-wide newest-first session sorting, deduplication, and optional filtering.

use crate::discovery::query_sessions;
use crate::state::{AgentProviderKey, RemoteSessionRecord};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use tbd_protocol::messages::agent_sessions::{
    ListAgentSessionsRequest, SessionDiscoveryScope, SessionSourceKind,
};

fn test_dir(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/test-runs/tbd_agents")
        .join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn defaults_to_computer_wide_newest_first_with_optional_filters() {
    let home = test_dir("index_home");
    let claude_dir = home.join(".claude").join("projects").join("p1");
    fs::create_dir_all(&claude_dir).unwrap();
    fs::write(
        claude_dir.join("older.jsonl"),
        r#"{"type":"user","sessionId":"older","cwd":"/work/mission_a","timestamp":"2026-05-01T10:00:00Z","message":{"content":"Old mission A"}}"#,
    )
    .unwrap();
    fs::write(
        claude_dir.join("newer.jsonl"),
        r#"{"type":"user","sessionId":"newer","cwd":"/work/unrelated_app","timestamp":"2026-05-05T10:00:00Z","message":{"content":"Unrelated newer app"}}"#,
    )
    .unwrap();

    let remote = vec![
        RemoteSessionRecord {
            provider: AgentProviderKey::Claude,
            session_id: "older".into(),
            title: "Old mission A".into(),
            cwd: Some("/work/mission_a".into()),
            updated_at_epoch_s: Some(1_777_629_600),
        },
        RemoteSessionRecord {
            provider: AgentProviderKey::Antigravity,
            session_id: "agy-newest".into(),
            title: "Antigravity live brief".into(),
            cwd: Some("/work/mission_a".into()),
            updated_at_epoch_s: Some(1_780_000_000),
        },
    ];

    let mut active_live = HashMap::new();
    active_live.insert(("antigravity".to_string(), "agy-newest".to_string()), 42);

    // Default request: scope = All, sorted strictly newest first.
    let (all_resp, _) = query_sessions(
        Some(&home),
        Path::new("/work/mission_a"),
        &remote,
        &active_live,
        None,
        &ListAgentSessionsRequest::default(),
    );
    assert_eq!(all_resp.total_matched, 3);
    assert_eq!(all_resp.sessions[0].session_id, "agy-newest");
    assert_eq!(all_resp.sessions[0].live_session_id, Some(42));
    assert_eq!(all_resp.sessions[1].session_id, "newer");
    assert_eq!(all_resp.sessions[2].session_id, "older");
    assert_eq!(all_resp.sessions[2].source, SessionSourceKind::Both);

    // Optional workspace scope filters out unrelated_app.
    let (ws_resp, _) = query_sessions(
        Some(&home),
        Path::new("/work/mission_a"),
        &remote,
        &active_live,
        None,
        &ListAgentSessionsRequest {
            scope: SessionDiscoveryScope::Workspace,
            ..Default::default()
        },
    );
    assert_eq!(ws_resp.total_matched, 2);
    assert!(ws_resp.sessions.iter().all(|s| s.session_id != "newer"));

    // Optional provider + query filter.
    let (q_resp, _) = query_sessions(
        Some(&home),
        Path::new("/work/mission_a"),
        &remote,
        &active_live,
        None,
        &ListAgentSessionsRequest {
            provider: Some("claude".into()),
            query: Some("unrelated".into()),
            ..Default::default()
        },
    );
    assert_eq!(q_resp.total_matched, 1);
    assert_eq!(q_resp.sessions[0].session_id, "newer");
}
