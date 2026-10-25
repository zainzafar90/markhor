use rusqlite::Connection;

use crate::op_error::OpError;

/* v22; bytes live on disk, never here */
pub const ATTACHMENTS_DDL: &str = "
CREATE TABLE attachments (
    attachment_id TEXT PRIMARY KEY,
    conversation_id TEXT NOT NULL REFERENCES conversations (conversation_id),
    name TEXT NOT NULL CHECK (name <> ''),
    mime TEXT NOT NULL,
    kind TEXT NOT NULL CHECK (kind IN ('image', 'file')),
    size INTEGER NOT NULL CHECK (size > 0),
    width INTEGER,
    height INTEGER,
    thumbnail BLOB,
    received INTEGER NOT NULL DEFAULT 0 CHECK (received >= 0 AND received <= size),
    state TEXT NOT NULL CHECK (state IN ('uploading', 'ready', 'claimed')),
    /* no foreign key: claimed before the receipt row */
    command_id TEXT,
    position INTEGER,
    as_file INTEGER NOT NULL DEFAULT 0 CHECK (as_file IN (0, 1)),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    CHECK ((state = 'claimed') = (command_id IS NOT NULL))
);
CREATE INDEX attachments_by_command ON attachments (command_id, position)
WHERE command_id IS NOT NULL;
CREATE INDEX attachments_unclaimed ON attachments (updated_at) WHERE state <> 'claimed';

ALTER TABLE blocks ADD COLUMN attachments TEXT;
";

const PATCH_STATUS_CHECK: &str = "
UPDATE sqlite_schema
SET sql = replace(sql, '''cancelled''))', '''cancelled'', ''steering'', ''delivered''))')
WHERE type = 'table' AND name = 'command_states';
";

const PATCHED: &str = "
SELECT COUNT(*) FROM sqlite_schema
WHERE type = 'table' AND name = 'command_states' AND sql LIKE '%''delivered''%'
";

/* v22; widening a CHECK needs no table rebuild */
pub fn allow_steer_statuses(conn: &Connection) -> Result<(), OpError> {
    let version: i64 = conn.query_row("PRAGMA schema_version", [], |row| row.get(0))?;

    conn.execute_batch("PRAGMA writable_schema = ON")?;

    let patched = conn
        .execute_batch(PATCH_STATUS_CHECK)
        .and_then(|()| conn.execute_batch(&format!("PRAGMA schema_version = {}", version + 1)));

    conn.execute_batch("PRAGMA writable_schema = OFF")?;
    patched?;

    let tables: i64 = conn.query_row(PATCHED, [], |row| row.get(0))?;

    if tables != 1 {
        return Err(OpError::Persistence(
            "command status check still refuses steers after the v22 patch".to_owned(),
        ));
    }

    Ok(())
}
