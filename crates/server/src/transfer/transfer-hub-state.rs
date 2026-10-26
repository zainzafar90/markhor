use rusqlite::{Connection, params};
use zenro_contract::ids::TransferId;
use zenro_contract::transfer::TransferState;

use crate::journal::append::now;
use crate::op_error::OpError;

/* a settled move never changes again */
pub fn set_transfer_state(
    conn: &Connection,
    id: TransferId,
    state: TransferState,
    reason: Option<&str>,
) -> Result<(), OpError> {
    conn.execute(
        "UPDATE transfers SET state = ?2, reason = ?3, releasing = ?4, updated_at = ?5
         WHERE transfer_id = ?1 AND state NOT IN ('committed', 'failed')",
        params![
            id.to_string(),
            state.as_str(),
            reason,
            state == TransferState::Unknown && releasing(conn, id)?,
            now(conn)?
        ],
    )?;

    Ok(())
}

fn releasing(conn: &Connection, id: TransferId) -> Result<bool, OpError> {
    Ok(conn.query_row(
        "SELECT releasing FROM transfers WHERE transfer_id = ?1",
        params![id.to_string()],
        |row| row.get(0),
    )?)
}

/* decided to undo: unknown until the target and the source confirm */
pub fn begin_release(conn: &Connection, id: TransferId, reason: &str) -> Result<(), OpError> {
    conn.execute(
        "UPDATE transfers SET state = 'unknown', reason = ?2, releasing = 1, updated_at = ?3
         WHERE transfer_id = ?1 AND state NOT IN ('committed', 'failed')",
        params![id.to_string(), reason, now(conn)?],
    )?;

    Ok(())
}

pub fn touch_target(conn: &Connection, id: TransferId) -> Result<(), OpError> {
    conn.execute(
        "UPDATE transfers SET target_touched = 1 WHERE transfer_id = ?1",
        params![id.to_string()],
    )?;

    Ok(())
}

pub fn touch_lock(conn: &Connection, id: TransferId) -> Result<(), OpError> {
    conn.execute(
        "UPDATE transfers SET lock_sent = 1 WHERE transfer_id = ?1",
        params![id.to_string()],
    )?;

    Ok(())
}
