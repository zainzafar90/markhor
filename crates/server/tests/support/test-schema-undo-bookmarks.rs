use rusqlite::Connection;

/* v24: messages could not be bookmarked */
const BACK_TO_V24: &str = "
DROP TABLE message_bookmarks;
UPDATE environment SET schema_version = 24;
";

pub fn undo_v25(conn: &Connection) {
    conn.execute_batch(BACK_TO_V24).unwrap();
}
