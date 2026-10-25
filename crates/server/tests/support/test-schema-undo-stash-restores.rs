use rusqlite::Connection;

/* v23: restore receipts were not stored */
const BACK_TO_V23: &str = "
DROP TABLE draft_stash_restores;
UPDATE environment SET schema_version = 23;
";

pub fn undo_v24(conn: &Connection) {
    crate::support::schema_undo_checkpoints::undo_v27(conn);
    crate::support::schema_undo_bookmarks::undo_v25(conn);
    conn.execute_batch(BACK_TO_V23).unwrap();
}
