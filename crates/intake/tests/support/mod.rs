#![allow(dead_code)]

pub mod faults;
pub mod http;

use rusqlite::Connection;
use tempfile::TempDir;
use zenro_intake::{Defaults, Store};

pub const ENV: &str = "env-test";
pub const CONV: &str = "conv-1";
pub const OTHER_CONV: &str = "conv-2";

pub fn defaults(model: &str) -> Defaults {
    Defaults {
        harness: "claude".into(),
        model: model.into(),
        permission_policy_ref: "policy:default".into(),
        workspace: "/scratch/conv-1".into(),
    }
}

/// A fresh on-disk database (never in-memory) with two conversations.
pub fn temp_store() -> (TempDir, Store) {
    let dir = tempfile::tempdir().expect("tempdir");
    let store = Store::open(&dir.path().join("intake.sqlite3"), ENV).expect("open");
    store
        .create_conversation(CONV, &defaults("model-a"))
        .expect("conv");
    store
        .create_conversation(OTHER_CONV, &defaults("model-a"))
        .expect("conv2");
    (dir, store)
}

/// Independent raw connection, as a second process would see the file.
pub fn raw(store: &Store) -> Connection {
    let conn = Connection::open(store.path()).expect("raw open");
    conn.busy_timeout(std::time::Duration::from_secs(10))
        .unwrap();
    conn
}

/// (commands, queue_items, events) row counts.
pub fn counts(store: &Store) -> (i64, i64, i64) {
    let conn = raw(store);
    let count = |table: &str| -> i64 {
        conn.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))
            .unwrap()
    };
    (count("commands"), count("queue_items"), count("events"))
}

/// Full journal contents, to prove rebuild/failure paths leave it untouched.
pub fn journal(store: &Store) -> Vec<(i64, String, String)> {
    let conn = raw(store);
    let mut stmt = conn
        .prepare("SELECT event_seq, event_type, payload FROM events ORDER BY event_seq")
        .unwrap();
    stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}
