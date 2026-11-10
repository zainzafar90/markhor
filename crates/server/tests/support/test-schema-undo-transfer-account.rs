use markhor_server::V_TRANSFER_ACCOUNT;
use rusqlite::Connection;

/* the version before: moves keep no destination account */
pub fn undo_transfer_account(conn: &Connection) {
    conn.execute_batch(&format!(
        "ALTER TABLE transfers DROP COLUMN target_account;
         UPDATE environment SET schema_version = {};",
        V_TRANSFER_ACCOUNT - 1
    ))
    .unwrap();
}
