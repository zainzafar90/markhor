use rusqlite::Connection;

/* v44: no worktree settings or setup steps */
pub fn undo_v45(conn: &Connection) {
    crate::support::schema_undo_run_ends::undo_v47(conn);
    conn.execute_batch(
        "DROP TABLE IF EXISTS pending_worktree_moves;
         DROP TABLE worktree_setup_steps;
         DROP TABLE worktree_settings;
         UPDATE environment SET schema_version = 44;",
    )
    .unwrap();
}
