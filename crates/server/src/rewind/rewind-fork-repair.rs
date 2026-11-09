use markhor_contract::block::user_block_id;
use markhor_contract::ids::{CommandId, ConversationId, NativeSessionId};
use markhor_contract::rewind::ForkRequest;
use rusqlite::{Connection, OptionalExtension, params};

use crate::command::receipt::parse_uuid;
use crate::dispatch::scheduler::Dispatcher;
use crate::op_error::OpError;
use crate::queue::claim::Claim;
use crate::queue::claim_session::{is_unbounded, session_for};
use crate::rewind::cut::write_cut;
use crate::rewind::fork_cut::{fork_cut, read_source};
use crate::rewind::service::Rewinds;

/* the source chat and the turn the fork kept */
fn fork_origin(
    conn: &Connection,
    chat: ConversationId,
) -> Result<(ConversationId, ForkRequest), OpError> {
    let origin: Option<(String, String)> = conn
        .query_row(
            "SELECT f.source_conversation_id, q.command_id FROM forks f
             JOIN command_states q ON q.run_id = f.source_run_id
             WHERE f.conversation_id = ?1",
            params![chat.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    let (source, command) =
        origin.ok_or_else(|| OpError::not_found("the fork's source turn is gone"))?;

    Ok((
        ConversationId(parse_uuid(&source)?),
        ForkRequest {
            conversation_id: chat,
            block_id: user_block_id(CommandId(parse_uuid(&command)?)),
        },
    ))
}

fn rewinds_of(ctx: &Dispatcher) -> Rewinds {
    Rewinds {
        store: ctx.store.clone(),
        adapters: ctx.adapters.clone(),
        checkpoints: ctx.checkpoints.clone(),
        warm: ctx.warm.clone(),
        recovering: ctx.recovering.clone(),
        folders: ctx.folder_locks.clone(),
        scheduler: ctx.scheduler.clone(),
        barriers: ctx.barriers.clone(),
    }
}

/* a fork stored before the tail pin: pin it as fork would now */
pub async fn repair_old_fork(ctx: &Dispatcher, claim: &mut Claim) -> Result<(), OpError> {
    let chat = claim.conversation_id;
    let (source_chat, request) = ctx.store.read(move |conn| fork_origin(conn, chat)).await?;
    let source = ctx
        .store
        .read(move |conn| read_source(conn, source_chat, &request))
        .await?;
    let cut = fork_cut(&rewinds_of(ctx), &source).await?;
    let stored = serde_json::to_string(&cut)?;
    let (native, resume, bounded) = session_for(String::new(), None, Some(stored))?;

    if is_unbounded(bounded.as_ref()) {
        return Err(OpError::invalid("the fork still has no start point"));
    }

    ctx.store
        .write(move |tx| write_cut(tx, chat, Some(&cut)))
        .await?;

    claim.native_session_id = NativeSessionId(native);
    claim.resume = resume;
    claim.cut = bounded;
    claim.refusal = None;

    Ok(())
}
