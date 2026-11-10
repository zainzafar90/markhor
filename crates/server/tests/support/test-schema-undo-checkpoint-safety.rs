use rusqlite::Connection;

pub fn undo_v30(conn: &Connection) {
    conn.execute_batch(
        "ALTER TABLE checkpoints DROP COLUMN scope_cwd;
         ALTER TABLE checkpoint_restores DROP COLUMN root_cwd;
         ALTER TABLE checkpoint_restores DROP COLUMN safety_modes;
         UPDATE environment SET schema_version = 29;",
    )
    .unwrap();
}
