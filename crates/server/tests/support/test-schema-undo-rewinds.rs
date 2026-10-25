use rusqlite::Connection;

/* v28: no hidden blocks, cut, rewinds or fork links */
const BACK_TO_V28: &str = "
DROP TABLE forks;
DROP TABLE run_native_turns;
DROP TABLE rewinds;
DROP INDEX blocks_rewound;
ALTER TABLE conversations DROP COLUMN cut;
ALTER TABLE blocks DROP COLUMN rewind_id;
UPDATE environment SET schema_version = 28;
";

pub fn undo_v29(conn: &Connection) {
    crate::support::schema_undo_checkpoint_safety::undo_v30(conn);
    conn.execute_batch(BACK_TO_V28).unwrap();
}
