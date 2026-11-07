use rusqlite::Connection;

use crate::op_error::OpError;

/* v51; NULL reads as default; safe twice */
pub fn add_tool_facts(conn: &Connection) -> Result<(), OpError> {
    let has_column: bool = conn.query_row(
        "SELECT COUNT(*) > 0 FROM pragma_table_info('blocks') WHERE name = 'tool_facts'",
        [],
        |row| row.get(0),
    )?;

    if !has_column {
        conn.execute_batch("ALTER TABLE blocks ADD COLUMN tool_facts TEXT;")?;
    }

    Ok(())
}
