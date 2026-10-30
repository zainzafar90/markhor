use markhor_contract::ids::RunId;
use rusqlite::{Connection, params};

use crate::op_error::OpError;

/* before the agent sees it, so reconcile can match */
pub fn record_sent_text(conn: &Connection, run_id: RunId, text: &str) -> Result<(), OpError> {
    conn.execute(
        "INSERT INTO run_inputs (run_id, sent_text) VALUES (?1, ?2)",
        params![run_id.to_string(), text],
    )?;

    Ok(())
}
