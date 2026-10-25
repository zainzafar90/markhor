use rusqlite::Connection;

/* v20: no attachments, no steer statuses */
const BACK_TO_V20: &str = "
DROP TABLE attachments;
ALTER TABLE blocks DROP COLUMN attachments;
UPDATE environment SET schema_version = 20;
";

const NARROW_STATUS_CHECK: &str = "
UPDATE sqlite_schema
SET sql = replace(sql, ', ''steering'', ''delivered''))', '))')
WHERE type = 'table' AND name = 'command_states';
";

/* leaves the database exactly as v20 shaped it */
pub fn undo_v21(conn: &Connection) {
    let version: i64 = conn
        .query_row("PRAGMA schema_version", [], |row| row.get(0))
        .unwrap();

    conn.execute_batch(BACK_TO_V20).unwrap();
    conn.execute_batch("PRAGMA writable_schema = ON").unwrap();
    conn.execute_batch(NARROW_STATUS_CHECK).unwrap();
    conn.execute_batch(&format!("PRAGMA schema_version = {}", version + 10))
        .unwrap();
    conn.execute_batch("PRAGMA writable_schema = OFF").unwrap();
}
