use rusqlite::Connection;

/* v27: no hidden blocks, cut, rewinds or fork links */
const BACK_TO_V27: &str = "
DROP TABLE forks;
DROP TABLE run_native_turns;
DROP TABLE rewinds;
DROP INDEX blocks_rewound;
ALTER TABLE conversations DROP COLUMN cut;
ALTER TABLE blocks DROP COLUMN rewind_id;
UPDATE environment SET schema_version = 27;
";

pub fn undo_v28(conn: &Connection) {
    conn.execute_batch(BACK_TO_V27).unwrap();
}
