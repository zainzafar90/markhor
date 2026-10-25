use rusqlite::Connection;

/* v18: no user-turn index */
const BACK_TO_V18: &str = "
DROP INDEX blocks_user_turns;
UPDATE environment SET schema_version = 18;
";

/* v17: no draft stash */
const BACK_TO_V17: &str = "
DROP TABLE draft_stash;
UPDATE environment SET schema_version = 17;
";

/* leaves the database exactly as v17 shaped it */
pub fn undo_v18(conn: &Connection) {
    undo_v19(conn);
    conn.execute_batch(BACK_TO_V17).unwrap();
}

/* leaves the database exactly as v18 shaped it */
pub fn undo_v19(conn: &Connection) {
    crate::support::schema_undo_inputs::undo_v20(conn);
    conn.execute_batch(BACK_TO_V18).unwrap();
}
