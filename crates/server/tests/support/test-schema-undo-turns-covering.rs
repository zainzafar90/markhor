use rusqlite::Connection;

/* v43: the user-turn index holds no block or rewind id */
pub fn undo_v44(conn: &Connection) {
    crate::support::schema_undo_worktree_settings::undo_v45(conn);
    conn.execute_batch(
        "DROP INDEX blocks_user_turns;
         CREATE INDEX blocks_user_turns ON blocks (conversation_id, ordinal)
             WHERE kind = 'user_text';
         UPDATE environment SET schema_version = 43;",
    )
    .unwrap();
}
