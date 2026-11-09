use markhor_server::V_SESSION_OWNERS;
use rusqlite::Connection;

/* back to the version before session owners */
pub fn undo_session_owners(conn: &Connection) {
    crate::support::schema_undo_transfer_account::undo_transfer_account(conn);

    conn.execute_batch(&format!(
        "DROP TABLE native_session_owners;
         UPDATE environment SET schema_version = {};",
        V_SESSION_OWNERS - 1
    ))
    .unwrap();
}
