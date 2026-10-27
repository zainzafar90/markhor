use rusqlite::Connection;

/* v40: no transfers, chat locks or inbox */
pub fn undo_v41(conn: &Connection) {
    crate::support::schema_undo_schedule_operation::undo_v42(conn);
    conn.execute_batch(
        "DROP TABLE transfer_inbox_blocks;
         DROP TABLE transfer_inbox;
         DROP TABLE chat_moves;
         DROP TABLE transfers;
         UPDATE environment SET schema_version = 40;",
    )
    .unwrap();
}
