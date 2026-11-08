use markhor_contract::tool_facts::ToolFacts;
use rusqlite::{Connection, params};

use crate::op_error::OpError;

/* default facts store as NULL, like old rows */
pub fn facts_column(facts: &ToolFacts) -> Result<Option<String>, OpError> {
    if facts.is_default() {
        return Ok(None);
    }

    Ok(Some(serde_json::to_string(facts)?))
}

/* NULL facts start as an empty object */
pub fn set_tool_exit(conn: &Connection, block_id: &str, code: i32) -> Result<(), OpError> {
    conn.execute(
        "UPDATE blocks SET tool_facts = json_set(COALESCE(tool_facts, '{}'), '$.exit_code', ?2)
         WHERE block_id = ?1",
        params![block_id, code],
    )?;

    Ok(())
}
