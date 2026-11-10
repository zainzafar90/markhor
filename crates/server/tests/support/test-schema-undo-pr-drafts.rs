use rusqlite::Connection;

/* v32: no pull request drafts */
pub fn undo_v33(conn: &Connection) {
    conn.execute_batch(
        "DROP TABLE pr_drafts;
         UPDATE environment SET schema_version = 32;",
    )
    .unwrap();
}
