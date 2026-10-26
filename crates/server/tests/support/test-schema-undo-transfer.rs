use rusqlite::Connection;

/* v39: no transfers, chat locks or inbox */
pub fn undo_v40(conn: &Connection) {
    conn.execute_batch(
        "DROP TABLE transfer_inbox_blocks;
         DROP TABLE transfer_inbox;
         DROP TABLE chat_moves;
         DROP TABLE transfers;
         UPDATE environment SET schema_version = 39;",
    )
    .unwrap();
}
