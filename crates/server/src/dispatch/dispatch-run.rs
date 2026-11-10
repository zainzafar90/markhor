use std::path::PathBuf;
use std::sync::Arc;

use markhor_adapter_fake::Point;
use markhor_contract::event::RunEndStatus;
use tokio::sync::watch;

use crate::dispatch::input::{Input, prepare_input};
use crate::dispatch::outcome::{ended, log_run_end};
use crate::dispatch::scheduler::Dispatcher;
use crate::op_error::OpError;
use crate::queue::claim::Claim;
use crate::run::record::{RunOutcome, RunScope, record_end};
use crate::schedule::auto_resume::arm_after_end;

#[path = "dispatch-launch.rs"]
mod launch;
#[path = "dispatch-retry.rs"]
mod retry;
#[path = "dispatch-start.rs"]
mod start;

use launch::{Launch, launch};
use retry::retry_fresh;

pub async fn run_claimed(ctx: Arc<Dispatcher>, claim: Claim, interrupt: watch::Receiver<bool>) {
    let scope = RunScope {
        meta: ctx.store.meta(),
        conversation_id: claim.conversation_id,
        command_id: claim.command_id,
        run_id: claim.run_id,
    };

    let cwd = PathBuf::from(&claim.cwd);

    if let Err(error) = drive(&ctx, claim, &scope, interrupt).await {
        tracing::error!(run_id = %scope.run_id, %error, "run recording failed mid-run");

        let outcome = RunOutcome::Unknown {
            reason: format!("server could not record the run: {error}"),
        };

        if let Err(error) = finish(&ctx, &scope, outcome).await {
            tracing::error!(run_id = %scope.run_id, %error, "boot recovery will mark this run");
        }
    }

    ctx.search_index.refresh_known(&cwd);
    ctx.mcp.revoke_run(scope.run_id);
    ctx.active_runs.remove(scope.run_id);
    ctx.barriers.reach(Point::AfterEnded).await;
    ctx.scheduler.notify_one();
}

/* dispatch step 2: start the turn */
async fn drive(
    ctx: &Arc<Dispatcher>,
    mut claim: Claim,
    scope: &RunScope,
    interrupt: watch::Receiver<bool>,
) -> Result<(), OpError> {
    ctx.barriers.reach(Point::AfterClaim).await;

    if *interrupt.borrow() {
        let outcome = ended(
            RunEndStatus::Interrupted,
            "interrupted before the turn started".to_owned(),
        );

        return finish(ctx, scope, outcome).await;
    }

    /* lost resume restarts from the original claim */
    let original = claim.clone();
    let input = match prepare_input(ctx, scope, &mut claim).await? {
        Input::Ready(input) => input,
        Input::Stop(outcome) => return finish(ctx, scope, outcome).await,
    };

    ctx.checkpoints.capture_start(scope, &claim.cwd).await;

    match launch(ctx, claim, input, scope, &interrupt).await? {
        Launch::Done => Ok(()),
        Launch::ResumeLost => retry_fresh(ctx, original, scope, &interrupt).await,
    }
}

pub async fn finish(
    ctx: &Arc<Dispatcher>,
    scope: &RunScope,
    outcome: RunOutcome,
) -> Result<(), OpError> {
    ctx.checkpoints.capture_end(scope).await;

    let scope = *scope;

    log_run_end(scope.run_id, &outcome);

    let adapters = ctx.adapters.clone();
    let now = ctx
        .barriers
        .clock()
        .now_unix()
        .map_err(OpError::Persistence)?;
    let armed = ctx
        .store
        .write(move |tx| {
            record_end(tx, &scope, outcome)?;
            arm_after_end(tx, &adapters, &scope, now)
        })
        .await?;

    if armed {
        ctx.schedule_wake.notify_one();
    }

    ctx.checkpoints.run_settled(&scope).await;

    Ok(())
}
