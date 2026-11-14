use markhor_contract::agent_mcp::{McpOutcome, McpToolCall, ProjectAgentToolsChanged};
use markhor_contract::event::Event;
use markhor_contract::ids::{ConversationId, ProjectId};
use rusqlite::Connection;

use crate::journal::append::{append_project, append_run_quiet, now};
use crate::mcp::project_tools::ProjectTools;
use crate::mcp::sessions::McpScope;
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::store::open::EnvironmentMeta;

/* journal keeps tool, outcome, reason; never arguments */
pub fn call_of(
    tool: &str,
    outcome: McpOutcome,
    reason: Option<&str>,
    target: Option<ConversationId>,
) -> McpToolCall {
    McpToolCall {
        tool: tool.chars().take(64).collect(),
        outcome,
        reason: reason.map(|text| text.chars().take(300).collect()),
        target,
    }
}

/* runs inside the tool's own mutation transaction */
pub fn record_in(
    tx: &Connection,
    meta: EnvironmentMeta,
    scope: McpScope,
    call: McpToolCall,
) -> Result<(), OpError> {
    append_run_quiet(
        tx,
        meta,
        &now(tx)?,
        scope.conversation_id,
        scope.run_id,
        Event::McpToolCalled(call),
    )?;

    Ok(())
}

pub fn record_ok_in(
    tx: &Connection,
    meta: EnvironmentMeta,
    scope: McpScope,
    tool: &str,
    target: Option<ConversationId>,
) -> Result<(), OpError> {
    record_in(tx, meta, scope, call_of(tool, McpOutcome::Ok, None, target))
}

/* project-level: no chat or run to name */
pub fn record_flip(
    tx: &Connection,
    meta: EnvironmentMeta,
    project: ProjectId,
    tools: ProjectTools,
    device: String,
) -> Result<(), OpError> {
    let change = ProjectAgentToolsChanged {
        project_id: project,
        enabled: tools.chat,
        show: tools.show,
        own_mcp: tools.own_mcp,
        device,
    };

    append_project(tx, meta, &now(tx)?, Event::ProjectAgentToolsChanged(change))?;

    Ok(())
}

pub async fn record(store: &Store, scope: McpScope, call: McpToolCall) -> Result<(), OpError> {
    let meta = store.meta();

    store
        .write(move |tx| record_in(tx, meta, scope, call))
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_tool_name_or_reason_is_cut_so_the_journal_stays_small() {
        let call = call_of(
            &"t".repeat(500),
            McpOutcome::Refused,
            Some(&"r".repeat(900)),
            None,
        );

        assert_eq!(call.tool.len(), 64);
        assert_eq!(call.reason.map(|text| text.len()), Some(300));
    }
}
