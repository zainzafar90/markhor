use rusqlite::Connection;

/* v32: no pull request drafts */
pub fn undo_v33(conn: &Connection) {
    crate::support::schema_undo_terminal::undo_v34(conn);
    conn.execute_batch(
        "DROP TABLE pr_drafts;
         UPDATE environment SET schema_version = 32;",
    )
    .unwrap();
}
