use rusqlite::Connection;

/* v19: no run inputs, end reasons or notices */
const BACK_TO_V19: &str = "
DROP TABLE run_inputs;
DELETE FROM blocks WHERE kind = 'notice';
ALTER TABLE blocks DROP COLUMN end_reason;
UPDATE environment SET schema_version = 19;
";

/* v19 shape; assumes no run.notice was journaled */
pub fn undo_v20(conn: &Connection) {
    let notices: bool = conn
        .query_row(
            "SELECT EXISTS (SELECT 1 FROM journal WHERE type = 'run.notice')",
            [],
            |row| row.get(0),
        )
        .unwrap();

    assert!(!notices, "v19 cannot represent run.notice");

    crate::support::schema_undo_import::undo_v21(conn);
    conn.execute_batch(BACK_TO_V19).unwrap();
}
