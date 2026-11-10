#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;

use rusqlite::Connection;

use crate::session_store_tests::seeded;

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();

    names.sort();

    names
}

fn live_wal_store() -> (crate::session_store_tests::Fixture, Connection) {
    let fx = seeded();
    let writer = Connection::open(&fx.db).unwrap();

    writer.pragma_update(None, "journal_mode", "wal").unwrap();
    writer.pragma_update(None, "wal_autocheckpoint", 0).unwrap();
    writer.execute("CREATE TABLE wal_marker (x)", []).unwrap();
    writer
        .execute("INSERT INTO wal_marker VALUES (7)", [])
        .unwrap();

    (fx, writer)
}

fn listing(dir: &Path) -> Vec<(String, u64, std::time::SystemTime)> {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap();
            let meta = entry.metadata().unwrap();

            (
                entry.file_name().to_string_lossy().into_owned(),
                meta.len(),
                meta.modified().unwrap(),
            )
        })
        .collect();

    files.sort();

    files
}

#[test]
fn uncheckpointed_wal_rows_are_read_through_the_copy() {
    let (fx, _writer) = live_wal_store();
    let dir = fx.db.parent().unwrap();
    let before = listing(dir);

    assert!(
        before
            .iter()
            .any(|(name, len, _)| name.ends_with("-wal") && *len > 0)
    );

    let conn = crate::session_sql::open_read_only(&fx.db).unwrap();
    let marker: i64 = conn
        .query_row("SELECT x FROM wal_marker", [], |r| r.get(0))
        .unwrap();

    assert_eq!(marker, 7);
    assert_ne!(conn.path().map(Path::new), Some(fx.db.as_path()));

    drop(conn);

    assert_eq!(listing(dir), before);
}

#[test]
fn a_wal_changing_during_the_copy_is_rejected() {
    let (fx, writer) = live_wal_store();
    let result = crate::session_open::open_with_hooks(&fx.db, u64::MAX, &|| {
        writer
            .execute("INSERT INTO wal_marker VALUES (8)", [])
            .unwrap();
    });

    assert!(matches!(
        result,
        Err(crate::session_sql::OpenError::Changed)
    ));
}

#[test]
fn a_wal_vanishing_during_the_copy_creates_nothing() {
    let (fx, writer) = live_wal_store();
    let dir = fx.db.parent().unwrap().to_owned();
    let result = crate::session_open::open_with_hooks(&fx.db, u64::MAX, &|| {
        for suffix in ["-wal", "-shm"] {
            std::fs::remove_file(format!("{}{suffix}", fx.db.display())).unwrap();
        }
    });

    assert!(matches!(
        result,
        Err(crate::session_sql::OpenError::Changed)
    ));
    assert!(!names(&dir).iter().any(|name| name.ends_with("-wal")));
    drop(writer);
}

#[test]
fn growth_past_the_budget_stops_the_copy() {
    let dir = tempfile::tempdir().unwrap();
    let from = dir.path().join("from");
    let to = dir.path().join("to");
    let mut left = 10;

    std::fs::write(&from, [0u8; 64]).unwrap();

    let error = crate::session_copy::copy_within(
        &from,
        &to,
        std::time::Instant::now() + std::time::Duration::from_secs(5),
        &mut left,
    )
    .unwrap_err();

    assert_eq!(error.kind(), std::io::ErrorKind::FileTooLarge);
}

#[test]
fn the_cap_is_shared_by_the_store_and_its_wal() {
    let (fx, _writer) = live_wal_store();
    let main = std::fs::metadata(&fx.db).unwrap().len();
    let result = crate::session_open::open_with_hooks(&fx.db, main, &|| {});

    assert!(matches!(
        result,
        Err(crate::session_sql::OpenError::TooLarge)
    ));
}
