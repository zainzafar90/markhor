use rusqlite::Connection;

use crate::op_error::OpError;

/* new chat defaults; null: none */
pub const V_PROJECT_DEFAULTS: i64 = 58;

const COLUMNS: [&str; 2] = ["default_acp_agent", "default_account_id"];

/* safe twice: older undo helpers leave these columns */
pub fn add_project_defaults(conn: &Connection) -> Result<(), OpError> {
    for column in COLUMNS {
        let has_column: bool = conn.query_row(
            "SELECT COUNT(*) > 0 FROM pragma_table_info('projects') WHERE name = ?1",
            [column],
            |row| row.get(0),
        )?;

        if !has_column {
            conn.execute_batch(&format!("ALTER TABLE projects ADD COLUMN {column} TEXT;"))?;
        }
    }

    Ok(())
}
