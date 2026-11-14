use markhor_contract::background_task::ShowBackgroundTasks;
use rusqlite::{Connection, params};

use crate::op_error::OpError;

pub fn read_switches(conn: &Connection) -> Result<ShowBackgroundTasks, OpError> {
    let shown = conn.query_row(
        "SELECT show_background_claude, show_background_codex, show_background_opencode
         FROM server_settings WHERE singleton = 1",
        [],
        |row| {
            Ok(ShowBackgroundTasks {
                claude: row.get(0)?,
                codex: row.get(1)?,
                opencode: row.get(2)?,
            })
        },
    )?;

    Ok(shown)
}

pub fn write_switches(conn: &Connection, shown: ShowBackgroundTasks) -> Result<(), OpError> {
    conn.execute(
        "UPDATE server_settings
         SET show_background_claude = ?1, show_background_codex = ?2,
             show_background_opencode = ?3
         WHERE singleton = 1",
        params![shown.claude, shown.codex, shown.opencode],
    )?;

    Ok(())
}
