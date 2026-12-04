use super::TestDir;
use crate::{
    CANONICAL_DB_FILENAME, CURRENT_SCHEMA_VERSION, CompositionStore, DEFAULT_MAX_DB_BYTES,
    DbConfig, LEGACY_DB_FILENAME,
};
use rusqlite::Connection;

#[test]
fn migrates_v3_legacy_tbd_db_with_wal_and_preserves_original_file() {
    let dir = TestDir::new("legacy_v3_migration");
    let legacy_path = dir.path.join(LEGACY_DB_FILENAME);

    let v2_comp = r#"["TBD_V2",["Darkforce","2026-10-11","2 Objects"],[["Land_HBarrier_5_F","\A3\Structures_F\Mil\Fortifications\HBarrier_5_F.p3d","[1000.0000,2000.0000,0.0000]",90,[[1,0,0],[0,0,1]],[],1,false,false,true,[0,0,90],"Object",[]]]]"#;
    let unversioned_comp = r#"[["B_MRAP_01_F","","[500,600,0]",0,[[0,1,0],[0,0,1]],[],1,false,false,true,[0,0,0],"Object",[]]]"#;

    let legacy_conn = Connection::open(&legacy_path).unwrap();
    legacy_conn
        .execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             CREATE TABLE filesystem (
                 path TEXT PRIMARY KEY,
                 data BLOB,
                 size INTEGER
             );",
        )
        .unwrap();
    legacy_conn
        .execute(
            "INSERT INTO filesystem (path, data, size) VALUES (?1, ?2, ?3)",
            ("Bases/FOB_Alpha", v2_comp.as_bytes(), v2_comp.len() as i64),
        )
        .unwrap();
    legacy_conn
        .execute(
            "INSERT INTO filesystem (path, data, size) VALUES (?1, ?2, ?3)",
            (
                "Convoy~ Patrol_1",
                unversioned_comp.as_bytes(),
                unversioned_comp.len() as i64,
            ),
        )
        .unwrap();
    legacy_conn
        .execute(
            "INSERT INTO filesystem (path, data, size) VALUES (?1, ?2, ?3)",
            ("EmptyFolder\\(Empty)", b"FOLDER".as_slice(), 6_i64),
        )
        .unwrap();

    let store = CompositionStore::new(DbConfig {
        root_dir: dir.path.clone(),
        max_db_bytes: DEFAULT_MAX_DB_BYTES,
    });

    assert_eq!(store.schema_version().unwrap(), CURRENT_SCHEMA_VERSION);
    drop(legacy_conn);

    assert!(legacy_path.exists());
    {
        let verify_legacy = Connection::open(&legacy_path).unwrap();
        let legacy_ver: i32 = verify_legacy
            .query_row("PRAGMA user_version;", [], |r| r.get(0))
            .unwrap();
        assert_eq!(legacy_ver, 0);
        let mut legacy_stmt = verify_legacy
            .prepare("SELECT path FROM filesystem ORDER BY path ASC")
            .unwrap();
        let legacy_keys: Vec<String> = legacy_stmt
            .query_map([], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        assert_eq!(
            legacy_keys,
            vec![
                "Bases/FOB_Alpha".to_string(),
                "Convoy~ Patrol_1".to_string(),
                "EmptyFolder\\(Empty)".to_string(),
            ]
        );
    }

    assert!(dir.path.join(CANONICAL_DB_FILENAME).exists());
    assert!(dir.path.join("tbd_3den_tools.db.v0.bak").exists());

    let listed = store.list().unwrap();
    assert_eq!(
        listed.paths,
        vec![
            "Bases/FOB_Alpha".to_string(),
            "Convoy/ Patrol_1".to_string(),
            "EmptyFolder/(Empty)".to_string(),
        ]
    );

    let read_v2 = store.read("Bases/FOB_Alpha").unwrap();
    assert_eq!(read_v2.data, v2_comp);
    assert_eq!(read_v2.size, v2_comp.len());

    let read_tilde = store.read("Convoy~ Patrol_1").unwrap();
    assert_eq!(read_tilde.path, "Convoy/ Patrol_1");
    assert_eq!(read_tilde.data, unversioned_comp);

    let read_folder = store.read("EmptyFolder/(Empty)").unwrap();
    assert_eq!(read_folder.data, "FOLDER");
}

#[test]
fn creates_pre_migration_backup_when_upgrading_v0_canonical_db_in_place() {
    let dir = TestDir::new("inplace_v0_backup");
    let canonical = dir.path.join(CANONICAL_DB_FILENAME);

    {
        let conn = Connection::open(&canonical).unwrap();
        conn.execute_batch(
            "CREATE TABLE filesystem (path TEXT PRIMARY KEY, data BLOB, size INTEGER);",
        )
        .unwrap();
        conn.execute(
            "INSERT INTO filesystem (path, data, size) VALUES ('Test/Item', X'5B5D', 2)",
            [],
        )
        .unwrap();
    }

    let store = CompositionStore::new(DbConfig {
        root_dir: dir.path.clone(),
        max_db_bytes: DEFAULT_MAX_DB_BYTES,
    });
    assert_eq!(store.schema_version().unwrap(), 1);

    let bak_path = dir.path.join("tbd_3den_tools.db.v0.bak");
    assert!(bak_path.exists());
    let bak_conn = Connection::open(&bak_path).unwrap();
    let bak_ver: i32 = bak_conn
        .query_row("PRAGMA user_version;", [], |r| r.get(0))
        .unwrap();
    assert_eq!(bak_ver, 0);
}
