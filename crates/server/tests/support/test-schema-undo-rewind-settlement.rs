use rusqlite::Connection;

pub fn undo_v32(conn: &Connection) {
    crate::support::schema_undo_pr_drafts::undo_v33(conn);
    conn.execute_batch(
        "ALTER TABLE run_dispatches DROP COLUMN recovery_session_id;
         ALTER TABLE checkpoint_restores DROP COLUMN rewind;
         UPDATE environment SET schema_version = 31;",
    )
    .unwrap();
}
