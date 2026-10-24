//! A hot rollback journal must make `Store::open` refuse, not recover it.
//! A writable inspection connection would roll the journal back into the
//! database file, mutating a file this build then refuses to own.
//!
//! The fixture comes from a child copy of this test binary, which builds a
//! synthetic database, spills dirty pages mid-transaction and exits without
//! running `Connection` drop. The parent observes only raw file bytes; any
//! SQL observer could itself trigger recovery.

mod support;

use std::path::{Path, PathBuf};
use std::process::Command;

use rusqlite::Connection;
use support::ENV;
use zenro_intake::Store;

const CHILD_ENV: &str = "ZENRO_TEST_HOT_JOURNAL_CHILD_DB";
const TEST_NAME: &str = "hot_rollback_journal_is_refused_byte_for_byte";
/// Rollback-journal header magic (SQLite file format §4.1).
const JOURNAL_MAGIC: [u8; 8] = [0xd9, 0xd5, 0x05, 0xf9, 0x20, 0xa1, 0x63, 0xd7];

/// Child role: leave a hot journal behind. Never returns.
fn make_hot_journal(path: &Path) -> ! {
    let conn = Connection::open(path).unwrap();
    let mode: String = conn
        .query_row("PRAGMA journal_mode = DELETE", [], |r| r.get(0))
        .unwrap();
    assert_eq!(mode, "delete", "rollback-journal mode, not WAL");
    conn.execute_batch(
        "PRAGMA synchronous = FULL;
         CREATE TABLE fill (x BLOB);
         WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 200)
         INSERT INTO fill SELECT randomblob(3000) FROM n;",
    )
    .unwrap();
    // A tiny cache forces dirty pages to spill to the database file, which
    // first requires the original pages to be synced into the journal.
    conn.execute_batch(
        "PRAGMA cache_size = 2;
         BEGIN IMMEDIATE;
         UPDATE fill SET x = zeroblob(3000);",
    )
    .unwrap();
    // Exit without dropping `conn`: no rollback, no journal cleanup.
    std::process::exit(0);
}

/// Every file in the fixture directory, by name, with its exact bytes.
fn raw_snapshot(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut files: Vec<(String, Vec<u8>)> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap();
            let name = entry.file_name().to_string_lossy().into_owned();
            (name, std::fs::read(entry.path()).unwrap())
        })
        .collect();
    files.sort();
    files
}

fn journal_path(db: &Path) -> PathBuf {
    let mut name = db.as_os_str().to_owned();
    name.push("-journal");
    PathBuf::from(name)
}

#[test]
fn hot_rollback_journal_is_refused_byte_for_byte() {
    if let Some(db) = std::env::var_os(CHILD_ENV) {
        make_hot_journal(Path::new(&db));
    }
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("hot.sqlite3");
    let status = Command::new(std::env::current_exe().unwrap())
        .args([TEST_NAME, "--exact", "--nocapture", "--test-threads=1"])
        .env(CHILD_ENV, &db)
        .status()
        .unwrap();
    assert!(status.success(), "fixture child failed: {status}");

    // Preconditions, observed as raw bytes only.
    let journal = std::fs::read(journal_path(&db)).expect("journal left behind");
    assert!(journal.len() > 512, "journal holds original pages");
    assert_eq!(journal[..8], JOURNAL_MAGIC, "valid, non-zeroed header");
    assert!(std::fs::metadata(&db).unwrap().len() > 0);
    let before = raw_snapshot(dir.path());

    let err = Store::open(&db, ENV).unwrap_err();
    assert!(
        matches!(err, zenro_intake::IntakeError::Invalid(ref m) if m.contains("inspect")),
        "{err:?}"
    );
    assert_eq!(
        raw_snapshot(dir.path()),
        before,
        "database, journal and sidecars byte-for-byte unchanged"
    );
}

#[test]
fn unreadable_non_sqlite_file_is_refused_byte_for_byte() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("garbage.sqlite3");
    std::fs::write(&db, vec![0x5a; 8192]).unwrap();
    let before = raw_snapshot(dir.path());

    let err = Store::open(&db, ENV).unwrap_err();
    assert!(
        matches!(err, zenro_intake::IntakeError::Invalid(ref m) if m.contains("inspect")),
        "{err:?}"
    );
    assert_eq!(raw_snapshot(dir.path()), before);
}
