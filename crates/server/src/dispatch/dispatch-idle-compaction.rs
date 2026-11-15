use markhor_contract::harness::Harness;
use markhor_contract::ids::{CommandId, ConversationId};

use crate::conversation::idle_compaction::idle_compaction_for;
use crate::dispatch::scheduler::Dispatcher;
use crate::op_error::OpError;

/* a resumed session idle past its cache compacts before the send */
pub async fn compacts_first(
    ctx: &Dispatcher,
    (conversation_id, command_id): (ConversationId, CommandId),
    harness: Harness,
    resume: bool,
    text: &str,
) -> Result<bool, OpError> {
    if !resume {
        return Ok(false);
    }

    let now_ms = ctx
        .barriers
        .clock()
        .now_unix()
        .map_err(OpError::Persistence)?
        .saturating_mul(1_000);
    let text = text.to_owned();
    let tokens = ctx
        .store
        .read(move |conn| {
            idle_compaction_for(conn, conversation_id, command_id, harness, &text, now_ms)
        })
        .await?;

    Ok(tokens.is_some())
}
