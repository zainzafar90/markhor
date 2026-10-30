#![allow(clippy::unwrap_used, clippy::expect_used)]

use rusqlite::Connection;

use super::{OUTCOMES_SQL, PENDING_SQL};

fn plan_of(conn: &Connection, sql: &str) -> String {
    let mut statement = conn.prepare(&format!("EXPLAIN QUERY PLAN {sql}")).unwrap();
    let params = vec![false; statement.parameter_count()];
    let rows = statement
        .query_map(rusqlite::params_from_iter(params), |row| {
            row.get::<_, String>(3)
        })
        .unwrap();
    let plan = rows.map(Result::unwrap).collect::<Vec<_>>().join("\n");

    println!("{plan}");
    plan
}

#[test]
fn outcomes_seek_the_run_end_index_then_the_primary_key() {
    let dir = tempfile::tempdir().unwrap();
    let (conn, _) = crate::store::open::open_writer(&dir.path().join("markhor.db")).unwrap();
    let plan = plan_of(&conn, OUTCOMES_SQL);

    assert!(
        plan.contains("blocks_run_ends (conversation_id=?)"),
        "{plan}"
    );
    assert!(plan.contains("(conversation_id=? AND ordinal=?)"), "{plan}");
    assert!(
        !plan.contains("SCAN b") && !plan.contains("SCAN e"),
        "{plan}"
    );
    assert!(!plan.contains("TEMP B-TREE"), "{plan}");
}

#[test]
fn pending_asks_read_partial_indexes_and_the_unique_block_id() {
    let dir = tempfile::tempdir().unwrap();
    let (conn, _) = crate::store::open::open_writer(&dir.path().join("markhor.db")).unwrap();
    let plan = plan_of(&conn, PENDING_SQL);

    assert!(plan.contains("INDEX pending_approvals"), "{plan}");
    assert!(plan.contains("INDEX pending_questions"), "{plan}");
    assert!(plan.contains("SEARCH b USING INDEX"), "{plan}");
    assert!(!plan.contains("SCAN b"), "{plan}");
}
