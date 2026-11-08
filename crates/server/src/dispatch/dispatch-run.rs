use std::path::PathBuf;
use std::sync::Arc;

use markhor_adapter_fake::Point;
use markhor_contract::adapter::TurnRequest;
use markhor_contract::event::RunEndStatus;
use tokio::sync::watch;

use crate::dispatch::input::{Input, prepare_input};
use crate::dispatch::outcome::{ended, log_run_end};
use crate::dispatch::pump::pump_events;
use crate::dispatch::scheduler::Dispatcher;
use crate::dispatch::signed_out::note_signed_out;
use crate::mcp::attach::turn_spawn;
use crate::mcp::children::queued_breach;
use crate::op_error::OpError;
use crate::process::own::current_identity;
use crate::queue::claim::Claim;
use crate::run::record::{RunOutcome, RunScope, record_end};
use crate::warm::policy::WarmFingerprint;

#[path = "dispatch-start.rs"]
mod start;

use start::{check_turn, start_turn};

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

    let (text, references, images) = match prepare_input(ctx, scope, &mut claim).await? {
        Input::Ready(input) => input,
        Input::Stop(outcome) => return finish(ctx, scope, outcome).await,
    };

    ctx.checkpoints.capture_start(scope, &claim.cwd).await;

    let conversation_id = claim.conversation_id;
    let harness = claim.harness;
    let claimed_mode = claim.controls.permission_mode;
    let claim_parent = claim.parent;
    let mut spawn =
        turn_spawn(&ctx.mcp, &ctx.store, conversation_id, claim.run_id, harness).await?;

    spawn.acp_agent = claim.acp_agent.clone();
    spawn.config_dir = claim.config_dir.clone();

    let account_dir = claim.config_dir.clone();

    let mut request = TurnRequest {
        run_id: claim.run_id,
        conversation_id,
        cwd: claim.cwd,
        text,
        images,
        model: claim.model,
        native_session_id: claim.native_session_id,
        resume: claim.resume,
        references,
        subagents: claim.subagents,
        controls: claim.controls,
        keep_warm: false,
        cut: claim.cut,
        spawn,
    };
    let fingerprint = WarmFingerprint::of(harness, &request);
    if let Err(outcome) = check_turn(ctx, harness, &request) {
        return finish(ctx, scope, outcome).await;
    }

    let warmth = match ctx.warm.before_turn(conversation_id, &fingerprint).await {
        Ok(warmth) => warmth,
        Err(reason) => {
            return finish(ctx, scope, ended(RunEndStatus::Failed, reason.to_owned())).await;
        }
    };

    /* a parked agent would outlive its token */
    request.keep_warm = warmth.keep_warm && request.spawn.mcp.is_none();

    /* one gate: mode read, agent start; lowering waits */
    let gate = ctx.mcp.launching().await;
    let breach = match claim_parent {
        Some(parent) => {
            ctx.store
                .read(move |conn| queued_breach(conn, parent, conversation_id, claimed_mode))
                .await?
        }
        None => None,
    };

    if let Some(reason) = breach {
        ctx.warm.start_failed(conversation_id, warmth).await;

        return finish(ctx, scope, ended(RunEndStatus::Failed, reason)).await;
    }

    ctx.barriers.reach(Point::AfterCeilingCheck).await;

    let started = start_turn(ctx, harness, request).await;

    drop(gate);

    let (handle, identity) = match started {
        Ok(started) => started,
        Err(outcome) => {
            ctx.agent_cli.invalidate(harness);
            ctx.warm.start_failed(conversation_id, warmth).await;

            return finish(ctx, scope, outcome).await;
        }
    };

    ctx.warm.started(&warmth, &identity).await;

    ctx.active_runs.attach_replies(
        scope.run_id,
        handle.decisions.clone(),
        handle.answers.clone(),
        handle.steers.clone(),
    );

    let pumped = pump_events(ctx, scope, handle, interrupt).await;
    let (outcome, parked) = match pumped {
        Ok(pumped) => pumped,
        Err(error) => {
            ctx.warm.release_unrecorded(conversation_id, harness).await;

            return Err(error);
        }
    };

    note_signed_out(ctx, harness, account_dir.as_deref(), &outcome).await;

    if parked {
        let identity = current_identity(&ctx.store, scope.run_id, identity).await;

        ctx.warm
            .settle(conversation_id, fingerprint, identity, &outcome)
            .await;
    }

    finish(ctx, scope, outcome).await
}

pub async fn finish(
    ctx: &Arc<Dispatcher>,
    scope: &RunScope,
    outcome: RunOutcome,
) -> Result<(), OpError> {
    ctx.checkpoints.capture_end(scope).await;

    let scope = *scope;

    log_run_end(scope.run_id, &outcome);

    ctx.store
        .write(move |tx| record_end(tx, &scope, outcome))
        .await?;
    ctx.checkpoints.run_settled(&scope).await;

    Ok(())
}
