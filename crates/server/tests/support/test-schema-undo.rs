use rusqlite::Connection;

const DROP_V8: &str = "
DROP INDEX conversations_by_project;
ALTER TABLE conversations DROP COLUMN archived_at;
ALTER TABLE conversations DROP COLUMN worktree_id;
ALTER TABLE conversations DROP COLUMN project_id;
DROP TABLE worktrees;
DROP TABLE project_references;
DROP TABLE projects;
";

const JOURNAL_NOT_NULL: &str = "
UPDATE sqlite_schema
SET sql = replace(sql, 'conversation_id TEXT,', 'conversation_id TEXT NOT NULL,')
WHERE type = 'table' AND name = 'journal';
";

/* leaves the database exactly as v7 shaped it */
pub fn undo_v8(conn: &Connection) {
    let version: i64 = conn
        .query_row("PRAGMA schema_version", [], |row| row.get(0))
        .unwrap();

    conn.execute_batch(DROP_V8).unwrap();
    conn.execute_batch("PRAGMA writable_schema = ON").unwrap();
    conn.execute_batch(JOURNAL_NOT_NULL).unwrap();
    conn.execute_batch(&format!("PRAGMA schema_version = {}", version + 10))
        .unwrap();
    conn.execute_batch("PRAGMA writable_schema = OFF").unwrap();
    conn.execute("UPDATE environment SET schema_version = 7", [])
        .unwrap();
}
