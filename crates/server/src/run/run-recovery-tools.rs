use rusqlite::{Connection, params};

use crate::op_error::OpError;
use crate::run::record::RunScope;
use crate::run::tools::record_tool_result;

pub const CLOSED_TOOL_TEXT: &str = "The server restarted before this tool reported a result.";

/* recovery only: a dead run's tools never finish */
pub fn close_open_tools(conn: &Connection, scope: &RunScope) -> Result<(), OpError> {
    let mut statement = conn.prepare(
        "SELECT tool_id FROM blocks WHERE run_id = ?1 AND kind = 'tool'
           AND is_error IS NULL AND output_preview IS NULL ORDER BY ordinal",
    )?;
    let open = statement
        .query_map(params![scope.run_id.to_string()], |row| {
            row.get::<_, String>(0)
        })?
        .collect::<Result<Vec<_>, _>>()?;

    drop(statement);

    for tool_id in open {
        record_tool_result(
            conn,
            scope,
            tool_id,
            true,
            CLOSED_TOOL_TEXT.to_owned(),
            None,
            &[],
        )?;
    }

    Ok(())
}
