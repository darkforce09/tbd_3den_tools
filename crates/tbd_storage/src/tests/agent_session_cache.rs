use super::TestDir;
use crate::LogFingerprintCache;

#[test]
fn agent_log_fingerprint_cache_matches_and_invalidates() {
    let dir = TestDir::new("agent_log_cache");
    let cache = LogFingerprintCache::new(&dir.path);

    cache
        .put_batch(&[
            (
                "claude:/tmp/session_a.jsonl".to_string(),
                "len=123:mtime=999".to_string(),
                r#"{"title":"Mission Planning"}"#.to_string(),
            ),
            (
                "codex:/tmp/session_b.jsonl".to_string(),
                "len=456:mtime=888".to_string(),
                r#"{"title":"Route Check"}"#.to_string(),
            ),
        ])
        .unwrap();

    let hits = cache
        .get_matching(&[
            (
                "claude:/tmp/session_a.jsonl".to_string(),
                "len=123:mtime=999".to_string(),
            ),
            (
                "codex:/tmp/session_b.jsonl".to_string(),
                "len=999:mtime=888".to_string(),
            ),
        ])
        .unwrap();

    assert_eq!(hits.len(), 1);
    assert_eq!(
        hits.get("claude:/tmp/session_a.jsonl").map(String::as_str),
        Some(r#"{"title":"Mission Planning"}"#)
    );
}
