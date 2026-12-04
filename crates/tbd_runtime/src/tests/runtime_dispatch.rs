//! Integration tests for `Runtime` static dispatch, UTF-8 chunking, terrain/mobility/SWT,
//! and `agents.*` provider & session discovery endpoints.

use crate::{DbConfig, Runtime};
use serde_json::json;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use tbd_protocol::{ErrorCode, ResponseEnvelope, ResponseStatus};

static TEST_SEQ: AtomicU64 = AtomicU64::new(1);

struct TempWorkspaceDir(PathBuf);

impl TempWorkspaceDir {
    fn new(tag: &str) -> Self {
        let id = TEST_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/test-runs/tbd_runtime")
            .join(format!("{tag}_{}_{}", std::process::id(), id));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for TempWorkspaceDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn roundtrips_large_unicode_composition_via_universal_router_chunking() {
    let tmp = TempWorkspaceDir::new("chunking");
    let runtime = Runtime::new(DbConfig {
        root_dir: tmp.0.clone(),
        max_db_bytes: 64 * 1024 * 1024,
    });

    let large_comp = format!(
        r#"["TBD_V2",["Darkforce","2026-11-16","500 Objects"],"{}"]"#,
        "Ümlaut_€_🎯_Object_".repeat(1500)
    );
    assert!(large_comp.len() > 25_000);

    let write_json = serde_json::to_string(&json!({
        "path": "MegaBases/Outpost_Alpha",
        "data": large_comp,
    }))
    .unwrap();
    let arma_quoted_write = format!("\"{}\"", write_json.replace('"', "\"\""));

    let write_out = runtime.dispatch_args("db.write", &[&arma_quoted_write], 10_240);
    assert_eq!(write_out.return_code, 0);
    let write_env: ResponseEnvelope = serde_json::from_str(&write_out.output).unwrap();
    assert!(write_env.ok);
    assert_eq!(write_env.status, ResponseStatus::Ok);

    let read_json = r#"{""path"":""MegaBases/Outpost_Alpha""}"#;
    let arma_quoted_read = format!("\"{read_json}\"");
    let read_out = runtime.dispatch_args("db.read", &[&arma_quoted_read], 10_240);
    assert_eq!(read_out.return_code, 0);
    let read_env: ResponseEnvelope = serde_json::from_str(&read_out.output).unwrap();
    assert!(read_env.ok);
    assert_eq!(read_env.status, ResponseStatus::Chunked);

    let transfer = read_env.transfer.expect("chunked descriptor expected");
    assert!(transfer.chunk_count >= 3);

    let mut assembled = String::new();
    for idx in 0..transfer.chunk_count {
        let id_arg = format!("\"{}\"", transfer.transfer_id);
        let idx_arg = idx.to_string();
        let part = runtime.dispatch_args("chunk.fetch", &[&id_arg, &idx_arg], 10_240);
        assert_eq!(part.return_code, 0);
        assembled.push_str(&part.output);
    }

    let decoded: serde_json::Value = serde_json::from_str(&assembled).unwrap();
    assert_eq!(decoded["data"], large_comp);
}

#[test]
fn db_only_runtime_reports_subsystem_unavailable_for_ai_namespaces() {
    let tmp = TempWorkspaceDir::new("db_only");
    let runtime = Runtime::new_db_only(DbConfig {
        root_dir: tmp.0.clone(),
        max_db_bytes: 16 * 1024 * 1024,
    });

    let err = runtime
        .dispatch_direct("terrain.map_digest", json!({}))
        .unwrap_err();
    assert_eq!(err.code, ErrorCode::SubsystemUnavailable);

    let err_agents = runtime
        .dispatch_direct("agents.list_providers", json!({}))
        .unwrap_err();
    assert_eq!(err_agents.code, ErrorCode::SubsystemUnavailable);

    for method in [
        "menu.get_state",
        "settings.list_categories",
        "attributes.list",
    ] {
        let err = runtime.dispatch_direct(method, json!({})).unwrap_err();
        assert_eq!(err.code, ErrorCode::SubsystemUnavailable, "{method}");
    }
}

#[test]
fn agents_namespace_lists_providers_and_polls_events_synchronously() {
    let tmp = TempWorkspaceDir::new("agents_sync");
    let runtime = Runtime::new(DbConfig {
        root_dir: tmp.0.clone(),
        max_db_bytes: 16 * 1024 * 1024,
    });

    let providers = runtime
        .dispatch_direct("agents.list_providers", json!({}))
        .unwrap();
    assert_eq!(providers["providers"].as_array().unwrap().len(), 7);

    let poll = runtime
        .dispatch_direct(
            "agents.poll_events",
            json!({ "after_seq": 0, "timeout_ms": 0 }),
        )
        .unwrap();
    assert_eq!(poll["has_new"], false);
    assert_eq!(poll["seq"], 0);
}
