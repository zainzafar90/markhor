use rusqlite::Connection;

/* v21: subscriptions had no device owner */
const BACK_TO_V21: &str = "
DROP TABLE push_subscription_owners;
UPDATE environment SET schema_version = 21;
";

pub fn undo_v22(conn: &Connection) {
    crate::support::schema_undo_stash_restores::undo_v23(conn);
    conn.execute_batch(BACK_TO_V21).unwrap();
}
