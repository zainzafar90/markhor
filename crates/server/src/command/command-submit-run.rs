use markhor_contract::command::SubmitCommand;
use markhor_contract::ids::ConversationId;
use markhor_contract::reply::AcceptedReply;

use crate::command::submit::{Accepted, SubmitContext, accept};
use crate::command::wake::wake;
use crate::op_error::OpError;

pub async fn submit_command(
    ctx: &SubmitContext,
    conversation_id: ConversationId,
    body: SubmitCommand,
) -> Result<AcceptedReply, OpError> {
    ctx.folders
        .admit_send(
            &ctx.store,
            conversation_id,
            Some(body.command_id),
            submit_admitted(ctx, conversation_id, body),
        )
        .await?
}

async fn submit_admitted(
    ctx: &SubmitContext,
    conversation_id: ConversationId,
    body: SubmitCommand,
) -> Result<AcceptedReply, OpError> {
    let meta = ctx.store.meta();
    let adapters = ctx.adapters.clone();
    let scheduler = ctx.scheduler.clone();
    let active_runs = ctx.active_runs.clone();

    let accepted = ctx
        .store
        .write_then(
            move |tx| accept(tx, meta, &adapters, conversation_id, &body),
            move |accepted: &Accepted| wake(&accepted.wake, &scheduler, &active_runs),
        )
        .await?;

    Ok(accepted.reply)
}
