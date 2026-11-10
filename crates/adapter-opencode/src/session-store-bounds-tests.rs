#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;

use markhor_contract::session_store::{SessionError, SessionStore};
use rusqlite::Connection;

use crate::session_store_tests::{query, seeded, session, store};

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

fn names(files: &[(String, Vec<u8>)]) -> Vec<&String> {
    files.iter().map(|(name, _)| name).collect()
}

#[test]
fn live_wal_store_is_read_without_touching_sidecars() {
    let fx = seeded();
    let writer = Connection::open(&fx.db).unwrap();

    writer.pragma_update(None, "journal_mode", "wal").unwrap();
    writer
        .execute(
            "UPDATE session SET title = 'wal title' WHERE id = 'ses_one'",
            [],
        )
        .unwrap();

    let dir = fx.db.parent().unwrap();
    let before = tree(dir);

    assert!(before.iter().any(|(name, _)| name.ends_with("-wal")));
    assert!(before.iter().any(|(name, _)| name.ends_with("-shm")));
    assert!(
        !store(&fx)
            .list(&query(&fx, 10))
            .unwrap()
            .sessions
            .is_empty()
    );
    let after = tree(dir);

    assert_eq!(names(&before), names(&after));

    for (b, a) in before.iter().zip(&after) {
        /* shm holds the live writer's read marks */
        if b.0.ends_with("-shm") {
            assert_eq!(b.1.len(), a.1.len());
        } else {
            assert_eq!((&b.0, &b.1), (&a.0, &a.1), "{} changed", b.0);
        }
    }
}

#[test]
fn a_wal_without_shm_is_refused_and_nothing_is_created() {
    let fx = seeded();
    let wal = format!("{}-wal", fx.db.display());

    std::fs::write(&wal, b"").unwrap();

    let dir = fx.db.parent().unwrap();
    let before = tree(dir);

    assert!(crate::session_sql::open_read_only(&fx.db).is_err());
    assert!(
        store(&fx)
            .list(&query(&fx, 10))
            .unwrap()
            .sessions
            .is_empty()
    );
    assert_eq!(tree(dir), before);
}

#[test]
fn oversized_titles_are_cut_and_oversized_paths_skipped() {
    let fx = seeded();
    let long = "t".repeat(100_000);
    let far = fx.project.join("x".repeat(5000));

    session(&fx, "ses_long", None, &fx.project, &long, 90);
    session(&fx, "ses_deep", None, &far, "far", 91);

    let conn = crate::session_sql::open_read_only(&fx.db).unwrap();
    let heads = crate::session_sql::heads(&conn, 50).unwrap();

    assert!(heads.iter().all(|head| head.title.chars().count() <= 256));
    assert!(heads.iter().any(|head| head.id == "ses_long"));
    assert!(heads.iter().all(|head| head.id != "ses_deep"));
}

#[test]
fn a_clean_wal_store_without_sidecars_fails_closed_and_creates_nothing() {
    let fx = seeded();
    let writer = Connection::open(&fx.db).unwrap();

    writer.pragma_update(None, "journal_mode", "wal").unwrap();
    drop(writer);

    let dir = fx.db.parent().unwrap();

    for suffix in ["-wal", "-shm"] {
        let sidecar = format!("{}{suffix}", fx.db.display());

        if Path::new(&sidecar).exists() {
            std::fs::remove_file(&sidecar).unwrap();
        }
    }

    let before = tree(dir);

    assert!(matches!(
        crate::session_sql::open_read_only(&fx.db),
        Err(crate::session_sql::OpenError::WalNeedsSidecars)
    ));
    assert!(matches!(
        store(&fx).list(&query(&fx, 10)),
        Err(SessionError::Unreadable(_))
    ));
    assert_eq!(tree(dir), before);
}

#[test]
fn non_ascii_and_reserved_path_characters_open_the_real_file() {
    let dir = tempfile::tempdir().unwrap();
    let nested = std::fs::canonicalize(dir.path())
        .unwrap()
        .join("プロジェクト é%23?x");

    std::fs::create_dir_all(&nested).unwrap();

    let db = nested.join("opencode.db");

    Connection::open(&db)
        .unwrap()
        .execute_batch("CREATE TABLE t (a); INSERT INTO t VALUES (7);")
        .unwrap();

    let conn = crate::session_sql::open_read_only(&db).unwrap();
    let value: i64 = conn.query_row("SELECT a FROM t", [], |r| r.get(0)).unwrap();

    assert_eq!(value, 7);
}
