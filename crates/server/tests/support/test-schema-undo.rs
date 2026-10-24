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

/* v8 usage: input_tokens, no split, no cost */
const USAGE_V8: &str = "
DROP TRIGGER journal_no_update;
UPDATE journal SET envelope = json_set(json_remove(envelope, '$.data.uncached_input_tokens',
        '$.data.cache_write_5m_tokens', '$.data.cache_write_1h_tokens',
        '$.data.reported_cost_usd'),
    '$.data.input_tokens', json_extract(envelope, '$.data.uncached_input_tokens'))
WHERE type = 'run.usage';
CREATE TRIGGER journal_no_update BEFORE UPDATE ON journal
BEGIN SELECT RAISE(ABORT, 'journal is append-only'); END;
UPDATE environment SET schema_version = 8;
";

/* leaves the database exactly as v8 shaped it */
pub fn undo_v9(conn: &Connection) {
    conn.execute_batch(USAGE_V8).unwrap();
}

/* leaves the database exactly as v7 shaped it */
pub fn undo_v8(conn: &Connection) {
    undo_v9(conn);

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
