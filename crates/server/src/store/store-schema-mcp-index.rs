/* v53; MCP lookups read one chat; safe twice */
pub const MCP_INDEX_DDL: &str = "
CREATE INDEX IF NOT EXISTS journal_mcp_by_chat ON journal (conversation_id, seq)
WHERE type = 'run.mcp_server';
";

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;

    #[test]
    fn the_index_can_be_applied_twice() {
        let conn = Connection::open_in_memory().unwrap();

        conn.execute_batch("CREATE TABLE journal (conversation_id TEXT, seq INTEGER, type TEXT)")
            .unwrap();
        conn.execute_batch(MCP_INDEX_DDL).unwrap();
        conn.execute_batch(MCP_INDEX_DDL).unwrap();
    }
}
