use rusqlite::Connection;

use crate::op_error::OpError;

/* NULL marks: unknown, find reads the reply */
pub const V_FIND_HIDDEN: i64 = 70;

const FIND_HIDDEN_DDL: &str = "
CREATE TABLE IF NOT EXISTS block_hidden (rowid INTEGER PRIMARY KEY, marks TEXT);

CREATE TRIGGER IF NOT EXISTS block_hidden_insert AFTER INSERT ON blocks
WHEN NEW.kind = 'assistant_text'
BEGIN INSERT OR REPLACE INTO block_hidden (rowid) VALUES (NEW.rowid); END;

CREATE TRIGGER IF NOT EXISTS block_hidden_text AFTER UPDATE OF text ON blocks
WHEN NEW.kind = 'assistant_text'
BEGIN UPDATE block_hidden SET marks = NULL WHERE rowid = NEW.rowid; END;

CREATE TRIGGER IF NOT EXISTS block_hidden_kind AFTER UPDATE OF kind ON blocks
BEGIN
    DELETE FROM block_hidden WHERE rowid = OLD.rowid;
    INSERT INTO block_hidden (rowid) SELECT NEW.rowid WHERE NEW.kind = 'assistant_text';
END;

CREATE TRIGGER IF NOT EXISTS block_hidden_delete AFTER DELETE ON blocks
BEGIN DELETE FROM block_hidden WHERE rowid = OLD.rowid; END;
";

/* open fills marks in batches from here */
const FILL_CURSOR: &str = "
CREATE TABLE IF NOT EXISTS block_hidden_fill (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    after INTEGER NOT NULL
);
INSERT OR IGNORE INTO block_hidden_fill (id, after) VALUES (1, -9223372036854775808);
";

/* safe twice */
pub fn add_find_hidden(conn: &Connection) -> Result<(), OpError> {
    conn.execute_batch(FIND_HIDDEN_DDL)?;
    conn.execute_batch(FILL_CURSOR)?;

    Ok(())
}
