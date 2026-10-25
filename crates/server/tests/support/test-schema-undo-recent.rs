use rusqlite::Connection;

/* v19: no attachments, no steer statuses */
const BACK_TO_V19: &str = "
DROP TABLE attachments;
ALTER TABLE blocks DROP COLUMN attachments;
UPDATE environment SET schema_version = 19;
";

const NARROW_STATUS_CHECK: &str = "
UPDATE sqlite_schema
SET sql = replace(sql, ', ''steering'', ''delivered''))', '))')
WHERE type = 'table' AND name = 'command_states';
";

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
    undo_v20(conn);
    conn.execute_batch(BACK_TO_V18).unwrap();
}

/* leaves the database exactly as v19 shaped it */
pub fn undo_v20(conn: &Connection) {
    let version: i64 = conn
        .query_row("PRAGMA schema_version", [], |row| row.get(0))
        .unwrap();

    conn.execute_batch(BACK_TO_V19).unwrap();
    conn.execute_batch("PRAGMA writable_schema = ON").unwrap();
    conn.execute_batch(NARROW_STATUS_CHECK).unwrap();
    conn.execute_batch(&format!("PRAGMA schema_version = {}", version + 10))
        .unwrap();
    conn.execute_batch("PRAGMA writable_schema = OFF").unwrap();
}
