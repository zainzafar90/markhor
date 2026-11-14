use markhor_contract::block::tool_block_id;
use markhor_contract::ids::{CommandId, ConversationId, RunId};
use markhor_contract::subagent_update::{SubagentStatus, SubagentUpdate};
use markhor_contract::tool_facts::{ToolFacts, ToolKind};
use rusqlite::{Connection, OptionalExtension, params};

use crate::command::receipt::parse_uuid;
use crate::history::block_tool_call::read_tool_call;
use crate::notes::parked_pending::ParkedPending;
use crate::op_error::OpError;
use crate::run::step_scope::StepScope;
use crate::run::subagent::record_subagent;
use crate::store::open::EnvironmentMeta;

/* a background child's move after its turn */
pub fn record_parked_subagent(
    conn: &Connection,
    meta: EnvironmentMeta,
    conversation_id: ConversationId,
    update: &SubagentUpdate,
    pending: &ParkedPending,
) -> Result<(), OpError> {
    if apply_parked(conn, meta, conversation_id, update)? {
        pending.put(conversation_id, update);
    }

    Ok(())
}

/* at run end, after tool blocks commit */
pub fn drain_parked_subagents(
    conn: &Connection,
    meta: EnvironmentMeta,
    conversation_id: ConversationId,
    pending: &ParkedPending,
) -> Result<(), OpError> {
    for update in pending.take(conversation_id) {
        apply_parked(conn, meta, conversation_id, &update)?;
    }

    Ok(())
}

/* true: its card is not written yet */
fn apply_parked(
    conn: &Connection,
    meta: EnvironmentMeta,
    conversation_id: ConversationId,
    update: &SubagentUpdate,
) -> Result<bool, OpError> {
    let Some(scope) = originating_run(conn, meta, conversation_id, &update.tool_id)? else {
        return Ok(!update.tool_id.is_empty());
    };
    let block_id = tool_block_id(scope.run_id, &update.tool_id);
    let Some(call) = read_tool_call(conn, &block_id)? else {
        return Ok(true);
    };
    let facts: ToolFacts = match call.tool_facts.as_deref() {
        Some(text) => serde_json::from_str(text)?,
        None => ToolFacts::default(),
    };
    let Some(mut card) = facts.subagent else {
        return Ok(facts.kind == ToolKind::Agent);
    };

    /* only running cards; bash tasks have none */
    if card.status != SubagentStatus::Running {
        return Ok(false);
    }

    let (steps, status) = (card.steps.clone(), card.status);

    card.apply(update);

    if card.steps == steps && card.status == status {
        return Ok(false);
    }

    record_subagent(conn, &scope, update.tool_id.clone(), *card)?;

    Ok(false)
}
fn originating_run(
    conn: &Connection,
    meta: EnvironmentMeta,
    conversation_id: ConversationId,
    tool_id: &str,
) -> Result<Option<StepScope>, OpError> {
    if tool_id.is_empty() {
        return Ok(None);
    }

    /* a burst's step has no command */
    let found: Option<(String, Option<String>)> = conn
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

    let command_id = match command {
        Some(text) => Some(CommandId(parse_uuid(&text)?)),
        None => None,
    };

    Ok(Some(StepScope {
        meta,
        conversation_id,
        command_id,
        run_id: RunId(parse_uuid(&run)?),
    }))
}
