use markhor_contract::block::tool_block_id;
use markhor_contract::ids::{CommandId, ConversationId, RunId};
use markhor_contract::subagent_update::{SubagentStatus, SubagentUpdate};
use markhor_contract::tool_facts::ToolFacts;
use rusqlite::{Connection, OptionalExtension, params};

use crate::command::receipt::parse_uuid;
use crate::history::block_tool_call::read_tool_call;
use crate::op_error::OpError;
use crate::run::record::RunScope;
use crate::run::subagent::record_subagent;
use crate::store::open::EnvironmentMeta;

/* a background child's move after its turn */
pub fn record_parked_subagent(
    conn: &Connection,
    meta: EnvironmentMeta,
    conversation_id: ConversationId,
    update: &SubagentUpdate,
) -> Result<(), OpError> {
    let Some(scope) = originating_run(conn, meta, conversation_id, &update.tool_id)? else {
        return Ok(());
    };
    let block_id = tool_block_id(scope.run_id, &update.tool_id);
    let stored = read_tool_call(conn, &block_id)?
        .and_then(|call| call.tool_facts)
        .map(|text| serde_json::from_str::<ToolFacts>(&text))
        .transpose()?
        .and_then(|facts| facts.subagent);

    /* only a running card; a bash task has none */
    let Some(mut facts) = stored.filter(|facts| facts.status == SubagentStatus::Running) else {
        return Ok(());
    };
    let (steps, status) = (facts.steps.clone(), facts.status);

    facts.apply(update);

    if facts.steps == steps && facts.status == status {
        return Ok(());
    }

    record_subagent(conn, &scope, update.tool_id.clone(), facts)
}

fn originating_run(
    conn: &Connection,
    meta: EnvironmentMeta,
    conversation_id: ConversationId,
    tool_id: &str,
) -> Result<Option<RunScope>, OpError> {
    if tool_id.is_empty() {
        return Ok(None);
    }

    let found: Option<(String, String)> = conn
        .query_row(
            "SELECT run_id, command_id FROM blocks
             WHERE conversation_id = ?1 AND kind = 'tool'
               AND substr(block_id, -length(?2) - 1) = ':' || ?2
             ORDER BY ordinal DESC LIMIT 1",
            params![conversation_id.to_string(), tool_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    let Some((run, command)) = found else {
        return Ok(None);
    };

    Ok(Some(RunScope {
        meta,
        conversation_id,
        command_id: CommandId(parse_uuid(&command)?),
        run_id: RunId(parse_uuid(&run)?),
    }))
}
