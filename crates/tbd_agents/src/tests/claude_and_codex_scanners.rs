//! Unit tests for computer-wide Claude Code, Codex, and Gemini CLI log scanners + transcript reader.

use crate::discovery::{read_session_transcript, scan_all_local_sessions};
use std::fs;
use std::path::PathBuf;
use tbd_storage::LogFingerprintCache;

fn test_dir(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/test-runs/tbd_agents")
        .join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn scans_claude_codex_and_gemini_logs_with_sqlite_cache_and_reads_transcript() {
    let home = test_dir("scanners_home");

    // 1. Claude Code log under ~/.claude/projects/<proj>/
    let claude_dir = home.join(".claude").join("projects").join("mission_altis");
    fs::create_dir_all(&claude_dir).unwrap();
    fs::write(
        claude_dir.join("claude-s1.jsonl"),
        concat!(
            r#"{"type":"user","sessionId":"claude-s1","cwd":"/missions/altis","timestamp":"2026-05-01T10:00:00Z","message":{"content":"Plan convoy ambush near Kavala"}}"#, "\n",
            r#"{"type":"assistant","sessionId":"claude-s1","cwd":"/missions/altis","timestamp":"2026-05-01T10:01:00Z","message":{"content":[{"type":"text","text":"Checking ridgeline viewsheds."}]}}"#, "\n",
        ),
    )
    .unwrap();

    // 2. Codex log under ~/.codex/sessions/2026/05/02/
    let codex_dir = home
        .join(".codex")
        .join("sessions")
        .join("2026")
        .join("05")
        .join("02");
    fs::create_dir_all(&codex_dir).unwrap();
    fs::write(
        codex_dir.join("rollout-codex-s2.jsonl"),
        concat!(
            r#"{"type":"session_meta","timestamp":"2026-05-02T12:00:00Z","payload":{"id":"codex-s2","cwd":"/projects/other_repo"}}"#, "\n",
            r#"{"type":"event_msg","timestamp":"2026-05-02T12:00:05Z","payload":{"type":"user_message","message":"Refactor Rust workspace into ECS"}}"#, "\n",
            r#"{"type":"event_msg","timestamp":"2026-05-02T12:00:30Z","payload":{"type":"agent_message","message":"Drafting modular crate boundaries."}}"#, "\n",
        ),
    )
    .unwrap();

    // 3. Gemini CLI chat log under ~/.gemini/tmp/<hash>/chats/
    let gemini_dir = home
        .join(".gemini")
        .join("tmp")
        .join("proj_hash")
        .join("chats");
    fs::create_dir_all(&gemini_dir).unwrap();
    fs::write(
        gemini_dir.join("gem-s3.json"),
        r#"{"sessionId":"gem-s3","cwd":"/missions/tanoa","startTime":"2026-05-03T08:00:00Z","lastUpdated":"2026-05-03T08:15:00Z","messages":[{"type":"user","content":"Find helicopter LZs on Tanoa"},{"type":"gemini","content":"Scanning clearings near Georgetown."}]}"#,
    )
    .unwrap();

    let cache = LogFingerprintCache::new(&home.join("cache"));
    let first = scan_all_local_sessions(&home, None, Some(&cache));
    assert_eq!(first.len(), 3);

    // Second scan hits SQLite fingerprint cache and returns identical results.
    let second = scan_all_local_sessions(&home, None, Some(&cache));
    assert_eq!(second.len(), 3);

    let claude = second.iter().find(|r| r.session_id == "claude-s1").unwrap();
    assert_eq!(claude.title, "Plan convoy ambush near Kavala");
    assert_eq!(claude.turn_count, 2);

    let transcript = read_session_transcript(claude, None, 50).unwrap();
    assert_eq!(transcript.entries.len(), 2);
    assert_eq!(transcript.entries[0].role, "user");
    assert_eq!(transcript.entries[1].role, "assistant");
}
