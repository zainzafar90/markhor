use markhor_contract::agent_mcp::{McpOutcome, McpToolCall};
use markhor_contract::event::Event;
use markhor_contract::ids::ConversationId;

use crate::journal::append::{append_run_quiet, now};
use crate::mcp::sessions::McpScope;
use crate::op_error::OpError;
use crate::store::handle::Store;

/* what the journal keeps: the tool, the outcome and a reason; no arguments */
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

pub async fn record(store: &Store, scope: McpScope, call: McpToolCall) -> Result<(), OpError> {
    let meta = store.meta();

    store
        .write(move |tx| {
            append_run_quiet(
                tx,
                meta,
                &now(tx)?,
                scope.conversation_id,
                scope.run_id,
                Event::McpToolCalled(call),
            )?;

            Ok(())
        })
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
