use rusqlite::Connection;

/* v20: no imported sessions or to-do lists */
const BACK_TO_V20: &str = "
DROP TABLE imported_sessions;
DROP TABLE todo_lists;
UPDATE environment SET schema_version = 20;
";

/* v20 shape; assumes no import or run.todos was journaled */
pub fn undo_v21(conn: &Connection) {
    crate::support::schema_undo_push_owners::undo_v22(conn);
    conn.execute_batch(BACK_TO_V20).unwrap();
}
