use rusqlite::Connection;

use crate::op_error::OpError;
use crate::store::schema_checkpoint_names::add_missing_column;

pub const V_RUN_END_SEQ: i64 = 60;

const BACKFILL: &str = "
UPDATE conversations SET last_run_end_seq = (
    SELECT MAX(seq) FROM journal
    WHERE journal.conversation_id = conversations.conversation_id AND type = 'run.ended'
)
WHERE last_run_end_seq IS NULL;
";

/* v59; safe twice; journal seq of the newest run.ended */
pub fn add_run_end_seq(conn: &Connection) -> Result<(), OpError> {
    add_missing_column(conn, "conversations", "last_run_end_seq", "INTEGER")?;

    Ok(conn.execute_batch(BACKFILL)?)
}
