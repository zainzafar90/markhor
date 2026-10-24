//! Opening a database this build does not own must not mutate it: no DDL,
//! no journal-mode change, no data change, before the refusal.

mod support;

use rusqlite::{Connection, OpenFlags};
use support::*;
use zenro_intake::{IntakeError, Store, Submission};

/// `(type, name, sql)` row of `sqlite_schema`.
type SchemaObject = (String, String, Option<String>);
/// Schema objects, journal mode, and every row rendered as text.
type DbFingerprint = (Vec<SchemaObject>, String, Vec<String>);

/// Schema objects, journal mode and every row of every table, read through a
/// read-only connection. Valid only for clean fixtures; a hot-journal fixture
/// is observed as raw bytes instead (see hot_journal.rs).
fn fingerprint(path: &std::path::Path) -> DbFingerprint {
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    let mut stmt = conn
        .prepare("SELECT type, name, sql FROM sqlite_schema ORDER BY type, name")
        .unwrap();
    let objects: Vec<SchemaObject> = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let mode: String = conn
        .query_row("PRAGMA journal_mode", [], |r| r.get(0))
        .unwrap();
    let mut rows = Vec::new();
    for (kind, name, _) in &objects {
        if kind == "table" && !name.starts_with("sqlite_") {
            let mut s = conn.prepare(&format!("SELECT * FROM \"{name}\"")).unwrap();
            let width = s.column_count();
            let dumped: Vec<String> = s
                .query_map([], |r| {
                    let cells: Vec<String> = (0..width)
                        .map(|i| format!("{:?}", r.get_ref(i).unwrap()))
                        .collect();
                    Ok(format!("{name}:{}", cells.join("|")))
                })
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap();
            rows.extend(dumped);
        }
    }
    (objects, mode, rows)
}

#[test]
fn unsupported_schema_version_is_refused_without_mutation() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("future.sqlite3");
    Connection::open(&path)
        .unwrap()
        .execute_batch(
            "CREATE TABLE environment (singleton INTEGER PRIMARY KEY, environment_id TEXT,
                 journal_generation INTEGER, schema_version INTEGER);
             INSERT INTO environment VALUES (1, 'env-test', 1, 999);
             CREATE TABLE future_data (x TEXT);
             INSERT INTO future_data VALUES ('keep me');",
        )
        .unwrap();
    let before = fingerprint(&path);
    assert_eq!(before.0.len(), 2);

    let err = Store::open(&path, ENV).unwrap_err();
    assert!(
        matches!(err, IntakeError::Invalid(ref m) if m.contains("999")),
        "{err:?}"
    );
    assert_eq!(
        fingerprint(&path),
        before,
        "older binary must not touch a newer database"
    );
}

#[test]
fn other_environment_is_refused_without_mutation() {
    let (dir, store) = temp_store();
    store
        .accept(CONV, "mac", &Submission::queue_next("cmd-1", "hi"))
        .unwrap();
    let path = dir.path().join("intake.sqlite3");
    drop(store);
    let before = fingerprint(&path);

    let err = Store::open(&path, "env-other").unwrap_err();
    assert!(matches!(err, IntakeError::Invalid(_)));
    assert_eq!(fingerprint(&path), before);
}

#[test]
fn foreign_database_without_environment_is_refused_without_mutation() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("foreign.sqlite3");
    Connection::open(&path)
        .unwrap()
        .execute_batch("CREATE TABLE notes (body TEXT); INSERT INTO notes VALUES ('mine');")
        .unwrap();
    let before = fingerprint(&path);

    assert!(matches!(
        Store::open(&path, ENV),
        Err(IntakeError::Invalid(_))
    ));
    assert_eq!(fingerprint(&path), before);
}

#[test]
fn fresh_database_initializes_and_reopens() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("new.sqlite3");
    let store = Store::open(&path, ENV).unwrap();
    store
        .create_conversation(CONV, &defaults("model-a"))
        .unwrap();
    drop(store);
    let first = fingerprint(&path);
    Store::open(&path, ENV).unwrap();
    assert_eq!(
        fingerprint(&path).0,
        first.0,
        "reopen adds no schema objects"
    );
    assert_eq!(first.1.to_lowercase(), "wal");
}
