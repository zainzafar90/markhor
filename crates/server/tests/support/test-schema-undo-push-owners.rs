use rusqlite::Connection;

/* v22: subscriptions had no device owner */
const BACK_TO_V22: &str = "
DROP TABLE push_subscription_owners;
UPDATE environment SET schema_version = 22;
";

pub fn undo_v23(conn: &Connection) {
    conn.execute_batch(BACK_TO_V22).unwrap();
}
