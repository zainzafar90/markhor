use rusqlite::Connection;

/* v27: no remembered merge methods */
const BACK_TO_V27: &str = "
DROP TABLE repo_merge_methods;
UPDATE environment SET schema_version = 27;
";

pub fn undo_v28(conn: &Connection) {
    conn.execute_batch(BACK_TO_V27).unwrap();
}
