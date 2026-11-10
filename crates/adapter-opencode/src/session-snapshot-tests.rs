#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;

use markhor_contract::session_store::SessionStore;
use rusqlite::Connection;

use crate::session_store_tests::{query, seeded, store};

fn tree(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| {
            let path = entry.unwrap().path();

            (
                path.file_name().unwrap().to_string_lossy().into_owned(),
                std::fs::read(&path).unwrap_or_default(),
            )
        })
        .collect();

    files.sort();

    files
}

fn clean_wal_store() -> crate::session_store_tests::Fixture {
    let fx = seeded();
    let writer = Connection::open(&fx.db).unwrap();

    writer.pragma_update(None, "journal_mode", "wal").unwrap();
    drop(writer);

    for suffix in ["-wal", "-shm"] {
        let sidecar = format!("{}{suffix}", fx.db.display());

        if Path::new(&sidecar).exists() {
            std::fs::remove_file(&sidecar).unwrap();
        }
    }

    fx
}

#[test]
fn a_clean_wal_store_without_sidecars_reads_a_private_copy() {
    let fx = clean_wal_store();
    let dir = fx.db.parent().unwrap();
    let before = tree(dir);
    let conn = crate::session_sql::open_read_only(&fx.db).unwrap();
    let count: i64 = conn
        .query_row("SELECT count(*) FROM session", [], |r| r.get(0))
        .unwrap();

    assert!(count > 0);
    assert!(store(&fx).list(&query(&fx, 10)).is_ok());
    assert_eq!(tree(dir), before);

    drop(conn);

    assert_eq!(tree(dir), before);
}

#[test]
fn the_private_copy_is_removed_on_drop() {
    let fx = clean_wal_store();
    let conn = crate::session_sql::open_read_only(&fx.db).unwrap();
    let copy = conn.path().map(std::path::PathBuf::from).unwrap();
    let parent = copy.parent().unwrap().to_owned();

    assert!(parent.exists());

    drop(conn);

    assert!(!parent.exists());
}

#[test]
fn a_store_over_the_size_cap_is_not_copied() {
    let fx = clean_wal_store();
    let result = crate::session_open::open_with_hooks(&fx.db, 1, &|| {});

    assert!(matches!(
        result,
        Err(crate::session_sql::OpenError::TooLarge)
    ));
}

#[test]
fn a_sidecar_appearing_during_the_copy_discards_it() {
    let fx = clean_wal_store();
    let wal = format!("{}-wal", fx.db.display());
    let result = crate::session_open::open_with_hooks(&fx.db, u64::MAX, &|| {
        std::fs::write(&wal, b"").unwrap();
    });

    assert!(matches!(
        result,
        Err(crate::session_sql::OpenError::Changed)
    ));
}

#[test]
fn a_changed_source_during_the_copy_discards_it() {
    let fx = clean_wal_store();
    let result = crate::session_open::open_with_hooks(&fx.db, u64::MAX, &|| {
        let mut file = std::fs::OpenOptions::new()
            .append(true)
            .open(&fx.db)
            .unwrap();

        std::io::Write::write_all(&mut file, b"x").unwrap();
    });

    assert!(matches!(
        result,
        Err(crate::session_sql::OpenError::Changed)
    ));
}
