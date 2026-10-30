#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::list_sql;
use crate::store::open::open_writer;

#[test]
fn listing_reads_settings_revision_and_output_seq_through_their_own_indexes() {
    let dir = tempfile::tempdir().unwrap();
    let (conn, _) = open_writer(&dir.path().join("markhor.sqlite3")).unwrap();
    let mut statement = conn
        .prepare(&format!("EXPLAIN QUERY PLAN {}", list_sql()))
        .unwrap();
    let plan = statement
        .query_map([false], |row| row.get::<_, String>(3))
        .unwrap()
        .map(|row| row.unwrap())
        .collect::<Vec<_>>()
        .join("\n");

    assert!(plan.contains("journal_settings_by_conversation"), "{plan}");
    assert!(plan.contains("journal_output_by_conversation"), "{plan}");
    assert!(!plan.contains("journal_by_type"), "{plan}");
}
