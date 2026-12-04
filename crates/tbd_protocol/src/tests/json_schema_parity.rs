use crate::catalog::{generate_ai_tools_schema_json, generate_protocol_schema_json};
use std::path::Path;

fn assert_schema_file_matches(rel_path: &str, expected: &str) {
    let schema_path = Path::new(env!("CARGO_MANIFEST_DIR")).join(rel_path);
    if std::env::var_os("UPDATE_SCHEMA").is_some() {
        if let Some(parent) = schema_path.parent() {
            std::fs::create_dir_all(parent).expect("create schemas directory");
        }
        std::fs::write(&schema_path, expected).expect("write committed schema file");
    }
    let committed = std::fs::read_to_string(&schema_path).unwrap_or_else(|err| {
        panic!(
            "failed to read committed schema at {} (set UPDATE_SCHEMA=1 to regenerate): {}",
            schema_path.display(),
            err
        )
    });
    assert_eq!(
        committed,
        expected,
        "{} is out of sync with crates/tbd_protocol types (set UPDATE_SCHEMA=1 to regenerate)",
        schema_path.display()
    );
}

#[test]
fn committed_schema_matches_protocol_types() {
    assert_schema_file_matches(
        "../../schemas/ipc_protocol.schema.json",
        &generate_protocol_schema_json(),
    );
    assert_schema_file_matches(
        "../../schemas/ai_tools.schema.json",
        &generate_ai_tools_schema_json(),
    );
}
