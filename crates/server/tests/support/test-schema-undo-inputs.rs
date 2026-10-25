use rusqlite::Connection;

/* v17: no run inputs, end reasons or notices */
const BACK_TO_V17: &str = "
DROP TABLE run_inputs;
DELETE FROM blocks WHERE kind = 'notice';
ALTER TABLE blocks DROP COLUMN end_reason;
UPDATE environment SET schema_version = 17;
";

/* v17 shape; assumes no run.notice was journaled */
pub fn undo_v18(conn: &Connection) {
    conn.execute_batch(BACK_TO_V17).unwrap();
}
