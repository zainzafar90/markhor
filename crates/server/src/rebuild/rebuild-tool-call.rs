use markhor_contract::block::tool_block_id;
use markhor_contract::ids::BlobId;
use markhor_contract::tool_facts::ToolFacts;
use rusqlite::Connection;

use crate::history::block_facts::facts_column;
use crate::history::block_tool_call::{ToolCallFields, set_tool_call};
use crate::history::block_write::{BlockRow, insert_block};
use crate::op_error::OpError;
use crate::rebuild::blocks::EventRow;

/* latest call for a tool wins, as live */
pub fn tool_call_block(
    conn: &Connection,
    row: &EventRow,
    tool_id: String,
    name: String,
    input_preview: String,
    input_blob_id: Option<BlobId>,
    facts: ToolFacts,
) -> Result<(), OpError> {
    let block_id = tool_block_id(row.run()?, &tool_id);
    let tool_facts = facts_column(&facts)?;
    let call = ToolCallFields {
        name: &name,
        input_preview: &input_preview,
        input_blob_id: input_blob_id.as_ref(),
        tool_facts: tool_facts.as_deref(),
    };

    if set_tool_call(conn, &block_id, &call)? {
        return Ok(());
    }

    let block = BlockRow {
        tool_id: Some(tool_id),
        name: Some(name),
        input_preview: Some(input_preview),
        input_blob_id,
        tool_facts,
        ..row.block(block_id, "tool")
    };

    insert_block(conn, row.conversation_id, block)
}
