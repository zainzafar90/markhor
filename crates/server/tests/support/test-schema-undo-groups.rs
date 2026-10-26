use rusqlite::Connection;

/* v35: no chat groups or attachment links */
pub fn undo_v36(conn: &Connection) {
    conn.execute_batch(
        "DROP TABLE attachment_links;
         DROP TABLE chat_group_members;
         DROP TABLE chat_groups;
         UPDATE environment SET schema_version = 35;",
    )
    .unwrap();
}
