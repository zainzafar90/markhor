use rusqlite::Connection;

use crate::op_error::OpError;
use crate::store::schema_checkpoint_names::add_missing_column;

/* on until a person turns an agent's list off */
pub const V_BACKGROUND_TASKS: i64 = 73;

const SWITCH_COLUMNS: [&str; 3] = [
    "show_background_claude",
    "show_background_codex",
    "show_background_opencode",
];

pub fn add_background_tasks(conn: &Connection) -> Result<(), OpError> {
    for column in SWITCH_COLUMNS {
        add_missing_column(
            conn,
            "server_settings",
            column,
            &format!("INTEGER NOT NULL DEFAULT 1 CHECK ({column} IN (0, 1))"),
        )?;
    }

    Ok(())
}
