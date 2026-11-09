use markhor_contract::ids::RunId;
use rusqlite::{Connection, params};

use crate::op_error::OpError;

/* before agent sees it; restart keeps first */
pub fn record_sent_text(conn: &Connection, run_id: RunId, text: &str) -> Result<(), OpError> {
    conn.execute(
        "INSERT INTO run_inputs (run_id, sent_text) VALUES (?1, ?2)
         ON CONFLICT (run_id) DO NOTHING",
        params![run_id.to_string(), text],
    )?;
    /* a fresh retry's own prompt, filled once */
    conn.execute(
        "UPDATE run_retries SET sent_text = ?2 WHERE run_id = ?1 AND sent_text IS NULL",
        params![run_id.to_string(), text],
    )?;

    Ok(())
}
