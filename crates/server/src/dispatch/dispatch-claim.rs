use std::sync::Arc;

use markhor_contract::event::RunEndStatus;
use markhor_contract::ids::{ConversationId, RunId};
use tokio::sync::watch;

use crate::dispatch::outcome::ended;
use crate::dispatch::run::{finish, run_claimed};
use crate::dispatch::scheduler::Dispatcher;
use crate::handoff::restart::restart_if_retired;
use crate::op_error::OpError;
use crate::queue::claim::{Claim, claim_next};
use crate::queue::claim_session::UNBOUNDED_FORK;
use crate::rewind::fork_repair::repair_old_fork;
use crate::run::record::RunScope;

pub async fn claim_command(
    ctx: &Dispatcher,
    conversation_id: ConversationId,
    run_id: RunId,
    expected_folder: Option<String>,
) -> Result<Option<Claim>, OpError> {
    if ctx.recovering.holds(conversation_id) {
        return Ok(None);
    }

    /* read inside admission turn, where claim runs */
    let held = ctx.agent_cli.updating_harnesses();

    let meta = ctx.store.meta();

    ctx.store
        .write(move |tx| {
            claim_in_folder(
                tx,
                meta,
                conversation_id,
                run_id,
                &held,
                expected_folder.as_deref(),
            )
        })
        .await
}

/* only this command fails; the pass goes on */
pub async fn fail_unidentified(
    ctx: &Arc<Dispatcher>,
    conversation_id: ConversationId,
    run_id: RunId,
    error: OpError,
) -> Result<(), OpError> {
    tracing::error!(%conversation_id, %error, "cannot identify work folder; failing command");

    let claimed = claim_command(ctx, conversation_id, run_id, None).await;

    match claimed {
        Ok(Some(claim)) => {
            tokio::spawn(fail_claimed(ctx.clone(), claim, error.to_string()));
        }
        Ok(None) => ctx.active_runs.remove(run_id),
        Err(error) => {
            ctx.active_runs.remove(run_id);

            return Err(error);
        }
    }

    Ok(())
}

/* an old fork is pinned and run; any other refusal ends the command */
pub async fn refuse_or_repair(
    ctx: Arc<Dispatcher>,
    mut claim: Claim,
    reason: &'static str,
    interrupt: watch::Receiver<bool>,
) {
    if reason == UNBOUNDED_FORK
        && let Err(error) = repair_old_fork(&ctx, &mut claim).await
    {
        tracing::warn!(chat = %claim.conversation_id, %error, "old fork not repaired");
    }

    match claim.refusal {
        Some(reason) => fail_claimed(ctx, claim, reason.to_owned()).await,
        None => run_claimed(ctx, claim, interrupt).await,
    }
}

pub async fn fail_claimed(ctx: Arc<Dispatcher>, claim: Claim, reason: String) {
    let scope = RunScope {
        meta: ctx.store.meta(),
        conversation_id: claim.conversation_id,
        command_id: claim.command_id,
        run_id: claim.run_id,
    };

    if let Err(error) = finish(&ctx, &scope, ended(RunEndStatus::Failed, reason)).await {
        tracing::error!(run_id = %scope.run_id, %error, "boot recovery will mark this run");
    }

    ctx.active_runs.remove(scope.run_id);
    ctx.scheduler.notify_one();
}

pub fn next_folder_matches(
    conn: &rusqlite::Connection,
    chat: ConversationId,
    folder: &str,
) -> Result<bool, OpError> {
    use rusqlite::OptionalExtension;

    let sql = format!(
        "SELECT r.cwd FROM command_states q
         JOIN conversations c ON c.conversation_id = q.conversation_id
         JOIN receipts r ON r.command_id = q.command_id
         WHERE q.conversation_id = ?1 AND {} ORDER BY q.queue_position LIMIT 1",
        crate::queue::ready::READY,
    );
    let cwd: Option<String> = conn
        .query_row(&sql, [chat.to_string()], |row| row.get(0))
        .optional()?;

    Ok(cwd.as_deref() == Some(folder))
}

pub fn claim_in_folder(
    conn: &rusqlite::Connection,
    meta: crate::store::open::EnvironmentMeta,
    chat: ConversationId,
    run: RunId,
    held: &[markhor_contract::harness::Harness],
    expected: Option<&str>,
) -> Result<Option<Claim>, OpError> {
    if let Some(folder) = expected
        && !next_folder_matches(conn, chat, folder)?
    {
        return Ok(None);
    }

    restart_if_retired(conn, meta, chat)?;
    claim_next(conn, chat, run, held)
}
