#![allow(clippy::unwrap_used, clippy::expect_used)]

use rusqlite::params;

use super::CHAT_RUNS_SQL;
use crate::store::open::open_writer;

#[test]
fn chat_usage_reads_its_own_blocks_and_never_scans_the_journal() {
    let dir = tempfile::tempdir().unwrap();
    let (conn, _) = open_writer(&dir.path().join("markhor.sqlite3")).unwrap();
    let mut statement = conn
        .prepare(&format!("EXPLAIN QUERY PLAN {CHAT_RUNS_SQL}"))
        .unwrap();
    let plan = statement
        .query_map(params!["conversation"], |row| row.get::<_, String>(3))
        .unwrap()
        .map(|row| row.unwrap())
        .collect::<Vec<_>>()
        .join("\n");

    assert!(!plan.contains("SCAN"), "{plan}");
    assert!(plan.contains("journal_by_type"), "{plan}");
}
