use rusqlite::Connection;

pub fn undo_v32(conn: &Connection) {
    conn.execute_batch(
        "ALTER TABLE run_dispatches DROP COLUMN recovery_session_id;
         ALTER TABLE checkpoint_restores DROP COLUMN rewind;
         UPDATE environment SET schema_version = 31;",
    )
    .unwrap();
}
