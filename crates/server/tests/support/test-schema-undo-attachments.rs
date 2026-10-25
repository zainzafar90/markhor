use rusqlite::Connection;

/* v21: no attachments, no steer statuses */
const BACK_TO_V21: &str = "
DROP TABLE attachments;
ALTER TABLE blocks DROP COLUMN attachments;
UPDATE environment SET schema_version = 21;
";

const NARROW_STATUS_CHECK: &str = "
UPDATE sqlite_schema
SET sql = replace(sql, ', ''steering'', ''delivered''))', '))')
WHERE type = 'table' AND name = 'command_states';
";

/* leaves the database exactly as v21 shaped it */
pub fn undo_v22(conn: &Connection) {
    crate::support::schema_undo_push_owners::undo_v23(conn);

    let version: i64 = conn
        .query_row("PRAGMA schema_version", [], |row| row.get(0))
        .unwrap();

    conn.execute_batch(BACK_TO_V21).unwrap();
    conn.execute_batch("PRAGMA writable_schema = ON").unwrap();
    conn.execute_batch(NARROW_STATUS_CHECK).unwrap();
    conn.execute_batch(&format!("PRAGMA schema_version = {}", version + 10))
        .unwrap();
    conn.execute_batch("PRAGMA writable_schema = OFF").unwrap();
}
