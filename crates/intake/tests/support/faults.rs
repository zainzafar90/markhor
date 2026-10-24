//! Real SQLite fault injection through a second connection; production code
//! has no test hooks. Two distinct failure points are modelled:
//! a statement abort inside the transaction, and a failing COMMIT itself.

use zenro_intake::Store;

use super::raw;

/// Aborts the `queue_items` INSERT after the event and receipt INSERTs have
/// already executed: proves statement failure rolls back the transaction.
/// This is NOT a COMMIT failure; `tx.commit()` is never reached.
pub fn abort_queue_insert_statement(store: &Store) {
    raw(store)
        .execute_batch(
            "CREATE TRIGGER inject_statement_abort BEFORE INSERT ON queue_items
             BEGIN SELECT RAISE(ABORT, 'injected statement abort'); END;",
        )
        .unwrap();
}

pub fn clear_statement_abort(store: &Store) {
    raw(store)
        .execute_batch("DROP TRIGGER inject_statement_abort;")
        .unwrap();
}

/// Makes COMMIT itself fail. Every acceptance statement succeeds, but the
/// queue insert also records a child row whose deferred foreign key has no
/// parent. With `foreign_keys = ON` (production connections enable it),
/// SQLite checks deferred constraints only at COMMIT, which then fails.
pub fn fail_at_commit(store: &Store) {
    raw(store)
        .execute_batch(
            "CREATE TABLE test_commit_parent (id INTEGER PRIMARY KEY);
             CREATE TABLE test_commit_child (
                 parent_id INTEGER REFERENCES test_commit_parent(id)
                     DEFERRABLE INITIALLY DEFERRED
             );
             CREATE TRIGGER inject_commit_failure AFTER INSERT ON queue_items
             BEGIN INSERT INTO test_commit_child VALUES (-1); END;",
        )
        .unwrap();
}

pub fn clear_commit_failure(store: &Store) {
    raw(store)
        .execute_batch("DROP TRIGGER inject_commit_failure;")
        .unwrap();
}

/// Every row of every authoritative and derived table, including
/// conversation revisions and the projection watermark.
pub fn durable_state(store: &Store) -> Vec<String> {
    let conn = raw(store);
    let mut out = Vec::new();
    for table in [
        "commands",
        "queue_items",
        "events",
        "conversations",
        "projection_meta",
        "queue_view",
        "test_commit_child",
    ] {
        let Ok(mut stmt) = conn.prepare(&format!("SELECT * FROM {table} ORDER BY 1")) else {
            continue; // test-only table absent in this scenario
        };
        let width = stmt.column_count();
        let rows = stmt
            .query_map([], |r| {
                let cells: Vec<String> = (0..width)
                    .map(|i| format!("{:?}", r.get_ref(i).unwrap()))
                    .collect();
                Ok(format!("{table}:{}", cells.join("|")))
            })
            .unwrap();
        out.extend(rows.map(Result::unwrap));
    }
    out
}
