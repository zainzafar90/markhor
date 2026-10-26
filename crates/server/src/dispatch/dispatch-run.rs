use std::sync::Arc;

use tokio::sync::watch;
use zenro_adapter_fake::Point;
use zenro_contract::adapter::TurnRequest;
use zenro_contract::context_window::is_compact_command;
use zenro_contract::event::RunEndStatus;
use zenro_contract::run_end::EndReason;

use crate::dispatch::outcome::ended;
use crate::dispatch::pump::pump_events;
use crate::dispatch::references::turn_input;
use crate::dispatch::scheduler::Dispatcher;
use crate::mcp::attach::turn_spawn;
use crate::op_error::OpError;
use crate::process::own::current_identity;
use crate::queue::claim::Claim;
use crate::run::input::record_sent_text;
use crate::run::record::{RunOutcome, RunScope, record_end};
use crate::warm::policy::WarmFingerprint;

#[path = "dispatch-start.rs"]
mod start;

use start::start_turn;

pub async fn run_claimed(ctx: Arc<Dispatcher>, claim: Claim, interrupt: watch::Receiver<bool>) {
    let scope = RunScope {
        meta: ctx.store.meta(),
        conversation_id: claim.conversation_id,
        command_id: claim.command_id,
        run_id: claim.run_id,
    };

    if let Err(error) = drive(&ctx, claim, &scope, interrupt).await {
        tracing::error!(run_id = %scope.run_id, %error, "run recording failed mid-run");

        let outcome = RunOutcome::Unknown {
            reason: format!("server could not record the run: {error}"),
        };

        if let Err(error) = finish(&ctx, &scope, outcome).await {
            tracing::error!(run_id = %scope.run_id, %error, "boot recovery will mark this run");
        }
    }

    ctx.mcp.revoke_run(scope.run_id);
    ctx.active_runs.remove(scope.run_id);
    ctx.barriers.reach(Point::AfterEnded).await;
    ctx.scheduler.notify_one();
}

/* dispatch step 2: start the turn */
async fn drive(
    ctx: &Arc<Dispatcher>,
    claim: Claim,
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

    if is_compact_command(&claim.text) && !claim.resume {
        let outcome = ended(
            RunEndStatus::Failed,
            "Nothing to compact: the agent has no session yet.".to_owned(),
        );

        return finish(ctx, scope, outcome).await;
    }

    let (text, references, images) = match turn_input(&ctx.store, &ctx.attachments, &claim).await {
        Ok(input) => input,
        Err(error) => {
            let outcome = ended(
                RunEndStatus::Failed,
                format!("could not prepare the turn input: {error}"),
            );

            return finish(ctx, scope, outcome).await;
        }
    };
    let (run_id, sent) = (claim.run_id, text.clone());

    ctx.store
        .write(move |tx| record_sent_text(tx, run_id, &sent))
        .await?;
    ctx.checkpoints.capture_start(scope, &claim.cwd).await;

    let conversation_id = claim.conversation_id;
    let harness = claim.harness;
    let mut spawn =
        turn_spawn(&ctx.mcp, &ctx.store, conversation_id, claim.run_id, harness).await?;

    spawn.acp_agent = claim.acp_agent.clone();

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
    let warmth = ctx.warm.before_turn(conversation_id, &fingerprint).await;

    /* a parked agent would outlive its token */
    request.keep_warm = warmth.keep_warm && request.spawn.mcp.is_none();

    let started = start_turn(ctx, harness, request).await;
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

    if matches!(
        outcome,
        RunOutcome::Ended {
            reason: Some(EndReason::SignedOut),
            ..
        }
    ) {
        ctx.agent_cli.invalidate(harness);
    }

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

    tracing::info!(run_id = %scope.run_id, ?outcome, "run ended");

    ctx.store
        .write(move |tx| record_end(tx, &scope, outcome))
        .await?;
    ctx.checkpoints.run_settled(&scope).await;

    Ok(())
}
