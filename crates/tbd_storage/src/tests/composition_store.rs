use super::TestDir;
use crate::{CompositionStore, DbConfig};
use tbd_protocol::{ErrorCode, ProtocolError};

#[test]
fn enforces_quota_and_path_validation() {
    let dir = TestDir::new("quota_and_validation");
    let store = CompositionStore::new(DbConfig {
        root_dir: dir.path.clone(),
        max_db_bytes: 512,
    });

    assert_eq!(
        ProtocolError::from(store.write("", "[]").unwrap_err()).code,
        ErrorCode::InvalidPath
    );
    assert_eq!(
        ProtocolError::from(store.write("a/../b", "[]").unwrap_err()).code,
        ErrorCode::InvalidPath
    );
    assert_eq!(
        ProtocolError::from(store.write("TooBig", &"x".repeat(1024)).unwrap_err()).code,
        ErrorCode::QuotaExceeded
    );
}

#[test]
fn crud_round_trip_works_cleanly() {
    let dir = TestDir::new("crud_round_trip");
    let store = CompositionStore::new(DbConfig {
        root_dir: dir.path.clone(),
        ..DbConfig::default()
    });

    assert!(store.list().unwrap().paths.is_empty());
    let written = store.write("Bases\\Alpha", "[\"TBD_V2\"]").unwrap();
    assert_eq!(written.path, "Bases/Alpha");
    assert_eq!(written.size, 10);

    let read = store.read("Bases/Alpha").unwrap();
    assert_eq!(read.data, "[\"TBD_V2\"]");
    assert_eq!(read.size, 10);

    assert!(store.delete("Bases/Alpha").unwrap().deleted);
    assert!(!store.delete("Bases/Alpha").unwrap().deleted);
}
