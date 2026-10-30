#![allow(clippy::unwrap_used, clippy::expect_used)]

use rusqlite::params;

use crate::history::block_select::QUEUED_BLOCKS_SQL;
use crate::store::open::open_writer;

fn plan(sql: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    let (conn, _) = open_writer(&dir.path().join("markhor.sqlite3")).unwrap();
    let mut statement = conn.prepare(&format!("EXPLAIN QUERY PLAN {sql}")).unwrap();
    let rows = statement
        .query_map(params!["conversation", 10_i64], |row| {
            row.get::<_, String>(3)
        })
        .unwrap();

    rows.map(|row| row.unwrap()).collect::<Vec<_>>().join("\n")
}

#[test]
fn queued_blocks_start_from_the_queued_index() {
    let plan = plan(QUEUED_BLOCKS_SQL);

    assert!(plan.contains("queued_commands"), "{plan}");
    assert!(!plan.contains("conversation_id=? AND ordinal<?"), "{plan}");
}
