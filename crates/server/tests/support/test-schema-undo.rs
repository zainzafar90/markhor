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

/* v8: input_tokens usage, no subagents setting */
const BACK_TO_V8: &str = "
DROP TRIGGER journal_no_update;
UPDATE journal SET envelope = json_remove(envelope, '$.data.subagents')
WHERE type = 'conversation.created';
UPDATE journal SET envelope = json_set(envelope, '$.data', json_object(
    'input_tokens', json_extract(envelope, '$.data.run.uncached_input_tokens'),
    'output_tokens', json_extract(envelope, '$.data.run.output_tokens'),
    'cache_read_tokens', json_extract(envelope, '$.data.run.cache_read_tokens'),
    'cache_write_tokens', json_extract(envelope, '$.data.run.cache_write_tokens')))
WHERE type = 'run.usage';
CREATE TRIGGER journal_no_update BEFORE UPDATE ON journal
BEGIN SELECT RAISE(ABORT, 'journal is append-only'); END;
DROP TABLE usage_checkpoints;
ALTER TABLE conversations DROP COLUMN subagents;
UPDATE environment SET schema_version = 8;
";

const NARROW_HARNESS_CHECKS: &str = "
UPDATE sqlite_schema
SET sql = replace(sql, '''opencode'', ''pi'', ''fake''', '''opencode'', ''fake''')
WHERE type = 'table' AND name IN ('conversations', 'projects');
";

/* v10: no limits table, settings events lack default_model */
const BACK_TO_V10: &str = "
DROP INDEX journal_by_type;
DROP TABLE usage_limits;
DROP TRIGGER journal_no_update;
UPDATE journal SET envelope = json_remove(envelope, '$.data.default_model')
WHERE type = 'conversation.settings_changed';
CREATE TRIGGER journal_no_update BEFORE UPDATE ON journal
BEGIN SELECT RAISE(ABORT, 'journal is append-only'); END;
UPDATE environment SET schema_version = 10;
";

/* v11: no settings revision index */
const BACK_TO_V11: &str = "
DROP INDEX journal_settings_by_conversation;
UPDATE environment SET schema_version = 11;
";

/* v13: no agent controls, settings events lack them */
const BACK_TO_V13: &str = "
ALTER TABLE command_states DROP COLUMN edited_text;
ALTER TABLE conversations DROP COLUMN effort;
ALTER TABLE conversations DROP COLUMN plan;
ALTER TABLE conversations DROP COLUMN permission_mode;
DROP TRIGGER journal_no_update;
UPDATE journal SET envelope = json_remove(envelope, '$.data.permission_mode', '$.data.plan',
    '$.data.effort')
WHERE type = 'conversation.settings_changed';
CREATE TRIGGER journal_no_update BEFORE UPDATE ON journal
BEGIN SELECT RAISE(ABORT, 'journal is append-only'); END;
UPDATE environment SET schema_version = 13;
";

/* v12: no chat marks; assumes none were journaled */
const BACK_TO_V12: &str = "
DROP INDEX journal_output_by_conversation;
ALTER TABLE conversations DROP COLUMN snooze_until;
ALTER TABLE conversations DROP COLUMN snooze_after_seq;
ALTER TABLE conversations DROP COLUMN pinned;
ALTER TABLE conversations DROP COLUMN seen_seq;
UPDATE environment SET schema_version = 12;
";

/* v14: no server settings, no parked agents */
const BACK_TO_V14: &str = "
DROP TABLE warm_processes;
DROP TABLE server_settings;
UPDATE environment SET schema_version = 14;
";

/* v16: no scripts, script runs or favourites */
const BACK_TO_V16: &str = "
DROP TABLE model_favourites;
DROP TABLE script_runs;
DROP TABLE project_scripts;
UPDATE environment SET schema_version = 16;
";

/* v17: no draft stash */
const BACK_TO_V17: &str = "
DROP TABLE draft_stash;
UPDATE environment SET schema_version = 17;
";

/* v15: no push subscriptions */
const BACK_TO_V15: &str = "
DROP TABLE push_subscriptions;
UPDATE environment SET schema_version = 15;
";

/* leaves the database exactly as v15 shaped it */
pub fn undo_v16(conn: &Connection) {
    undo_v17(conn);
    conn.execute_batch(BACK_TO_V15).unwrap();
}

/* leaves the database exactly as v16 shaped it */
pub fn undo_v17(conn: &Connection) {
    undo_v18(conn);
    conn.execute_batch(BACK_TO_V16).unwrap();
}

/* leaves the database exactly as v17 shaped it */
pub fn undo_v18(conn: &Connection) {
    crate::support::schema_undo_inputs::undo_v19(conn);
    conn.execute_batch(BACK_TO_V17).unwrap();
}

/* leaves the database exactly as v14 shaped it */
pub fn undo_v15(conn: &Connection) {
    undo_v16(conn);
    conn.execute_batch(BACK_TO_V14).unwrap();
}

/* leaves the database exactly as v13 shaped it */
pub fn undo_v14(conn: &Connection) {
    undo_v15(conn);
    conn.execute_batch(BACK_TO_V13).unwrap();
}

/* leaves the database exactly as v12 shaped it */
pub fn undo_v13(conn: &Connection) {
    undo_v14(conn);
    conn.execute_batch(BACK_TO_V12).unwrap();
}

/* leaves the database exactly as v11 shaped it */
pub fn undo_v12(conn: &Connection) {
    undo_v13(conn);
    conn.execute_batch(BACK_TO_V11).unwrap();
}

/* leaves the database exactly as v10 shaped it */
pub fn undo_v11(conn: &Connection) {
    undo_v12(conn);
    conn.execute_batch(BACK_TO_V10).unwrap();
}

/* leaves the database exactly as v9 shaped it */
pub fn undo_v10(conn: &Connection) {
    undo_v11(conn);

    let version: i64 = conn
        .query_row("PRAGMA schema_version", [], |row| row.get(0))
        .unwrap();

    conn.execute_batch("PRAGMA writable_schema = ON").unwrap();
    conn.execute_batch(NARROW_HARNESS_CHECKS).unwrap();
    conn.execute_batch(&format!("PRAGMA schema_version = {}", version + 10))
        .unwrap();
    conn.execute_batch("PRAGMA writable_schema = OFF").unwrap();
    conn.execute("UPDATE environment SET schema_version = 9", [])
        .unwrap();
}

/* leaves the database exactly as v8 shaped it */
pub fn undo_v9(conn: &Connection) {
    undo_v10(conn);
    conn.execute_batch(BACK_TO_V8).unwrap();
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
