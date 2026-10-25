use rusqlite::Connection;

/* v22: restore receipts were not stored */
const BACK_TO_V22: &str = "
DROP TABLE draft_stash_restores;
UPDATE environment SET schema_version = 22;
";

pub fn undo_v23(conn: &Connection) {
    conn.execute_batch(BACK_TO_V22).unwrap();
}
