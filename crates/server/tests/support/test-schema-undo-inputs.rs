use rusqlite::Connection;

/* v18: no run inputs, end reasons or notices */
const BACK_TO_V18: &str = "
DROP TABLE run_inputs;
DELETE FROM blocks WHERE kind = 'notice';
ALTER TABLE blocks DROP COLUMN end_reason;
UPDATE environment SET schema_version = 18;
";

/* v18 shape; assumes no run.notice was journaled */
pub fn undo_v19(conn: &Connection) {
    conn.execute_batch(BACK_TO_V18).unwrap();
}
