use markhor_contract::block::tool_block_id;
use markhor_contract::event::Event;
use markhor_contract::event_tool::ToolCallFacts;
use markhor_contract::subagent_facts::SubagentFacts;
use markhor_contract::tool_facts::ToolFacts;
use rusqlite::Connection;

use crate::history::block_facts::facts_column;
use crate::history::block_tool_call::{ToolCallFields, read_tool_call, set_tool_call};
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::run::record::RunScope;

/* rides the Agent call's own event; readers need no new type */
pub fn record_subagent(
    conn: &Connection,
    scope: &RunScope,
    tool_id: String,
    subagent: SubagentFacts,
) -> Result<(), OpError> {
    let block_id = tool_block_id(scope.run_id, &tool_id);
    let Some(call) = read_tool_call(conn, &block_id)? else {
        tracing::warn!(run_id = %scope.run_id, "sub-agent progress for an unknown call ignored");

        return Ok(());
    };
    let mut facts: ToolFacts = match call.tool_facts.as_deref() {
        Some(text) => serde_json::from_str(text)?,
        None => ToolFacts::default(),
    };

    facts.subagent = Some(subagent);

    let column = facts_column(&facts)?;
    let fields = ToolCallFields {
        name: &call.name,
        input_preview: &call.input_preview,
        input_blob_id: call.input_blob_id.as_ref(),
        tool_facts: column.as_deref(),
    };

    set_tool_call(conn, &block_id, &fields)?;

    let event = Event::RunToolCall(ToolCallFacts {
        tool_id,
        name: call.name,
        input_preview: call.input_preview,
        input_blob_id: call.input_blob_id,
        facts,
    });

    scope.journal(conn, &now(conn)?, event)
}
