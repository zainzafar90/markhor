use rusqlite::Connection;

use crate::op_error::OpError;
use crate::store::schema_checkpoint_names::add_missing_column;

pub const V_CACHE_NOTICE: i64 = 76;

/* last model call and context; null: unknown */
pub fn add_cache_notice_columns(conn: &Connection) -> Result<(), OpError> {
    add_missing_column(conn, "conversations", "last_model_at", "TEXT")?;
    add_missing_column(conn, "conversations", "context_tokens", "INTEGER")
}

/* same rule as live writes: the newest reading */
const LATEST: &str = "SELECT {} FROM journal j
    WHERE j.conversation_id = conversations.conversation_id
      AND j.type IN ('run.context', 'run.compacted')
    ORDER BY j.seq DESC LIMIT 1";

pub fn backfill_cache_notice(conn: &Connection) -> Result<(), OpError> {
    let at = LATEST.replace("{}", "json_extract(j.envelope, '$.at')");
    let tokens = LATEST.replace(
        "{}",
        "CASE j.type WHEN 'run.context' THEN json_extract(j.envelope, '$.data.used_tokens')
         ELSE json_extract(j.envelope, '$.data.after_tokens') END",
    );

    conn.execute_batch(&format!(
        "UPDATE conversations SET last_model_at = ({at}), context_tokens = ({tokens})"
    ))?;

    Ok(())
}
