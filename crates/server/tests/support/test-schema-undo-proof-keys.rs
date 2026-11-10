use markhor_server::V_PROOF_KEYS;
use rusqlite::Connection;

/* the version before: no device proof keys */
pub fn undo_proof_keys(conn: &Connection) {
    conn.execute_batch(&format!(
        "DROP TABLE device_proof_keys;
         UPDATE environment SET schema_version = {};",
        V_PROOF_KEYS - 1
    ))
    .unwrap();
}
