/* ported from T3 Code (MIT): provider-opencode v2/adapter.ts, session per run */
use markhor_contract::ids::{NativeSessionId, RunId};
use rusqlite::{Connection, OptionalExtension, params};

use crate::op_error::OpError;

/* none: the run never reported a session */
pub fn session_of_run(conn: &Connection, run: RunId) -> Result<Option<NativeSessionId>, OpError> {
    let found: Option<Option<String>> = conn
        .query_row(
            "SELECT json_extract(envelope, '$.data.native_session_id') FROM journal
             WHERE run_id = ?1 AND type = 'run.started' ORDER BY seq DESC LIMIT 1",
            params![run.to_string()],
            |row| row.get(0),
        )
        .optional()?;

    Ok(found.flatten().map(NativeSessionId))
}
