use std::sync::Arc;
use std::time::Duration;

use tokio::sync::watch;
use zenro_adapter_fake::Point;
use zenro_contract::adapter::{TurnEndStatus, TurnHandle, TurnRequest};
use zenro_contract::context_window::is_compact_command;
use zenro_contract::event::RunEndStatus;
use zenro_contract::harness::Harness;

use crate::dispatch::pump::pump_events;
use crate::dispatch::references::turn_input;
use crate::dispatch::scheduler::Dispatcher;
use crate::op_error::OpError;
use crate::process::own::{owned_process, remember_process};
use crate::process::record::OwnedProcess;
use crate::queue::claim::Claim;
use crate::run::record::{RunOutcome, RunScope, record_end};

const START_TIMEOUT: Duration = Duration::from_secs(30);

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
        let outcome = RunOutcome::Ended {
            status: RunEndStatus::Interrupted,
            error: Some("interrupted before the turn started".to_owned()),
        };

        return finish(ctx, scope, outcome).await;
    }

    if is_compact_command(&claim.text) && !claim.resume {
        let outcome = RunOutcome::Ended {
            status: RunEndStatus::Failed,
            error: Some("Nothing to compact: the agent has no session yet.".to_owned()),
        };

        return finish(ctx, scope, outcome).await;
    }

    let (text, references) = match turn_input(&ctx.store, &claim).await {
        Ok(input) => input,
        Err(error) => {
            let outcome = RunOutcome::Ended {
                status: RunEndStatus::Failed,
                error: Some(format!("could not read project references: {error}")),
            };

            return finish(ctx, scope, outcome).await;
        }
    };
    let request = TurnRequest {
        run_id: claim.run_id,
        cwd: claim.cwd,
        text,
        model: claim.model,
        native_session_id: claim.native_session_id,
        resume: claim.resume,
        references,
        subagents: claim.subagents,
        controls: claim.controls,
    };

    let (handle, owned) = match start_turn(ctx, claim.harness, request).await {
        Ok(started) => started,
        Err(outcome) => return finish(ctx, scope, outcome).await,
    };

    remember_process(&ctx.store, owned).await;

    ctx.active_runs.attach_replies(
        scope.run_id,
        handle.decisions.clone(),
        handle.answers.clone(),
    );

    let outcome = pump_events(ctx, scope, handle, interrupt).await?;

    finish(ctx, scope, outcome).await
}

async fn start_turn(
    ctx: &Arc<Dispatcher>,
    harness: Harness,
    request: TurnRequest,
) -> Result<(TurnHandle, Option<OwnedProcess>), RunOutcome> {
    let Some(adapter) = ctx.adapters.get(harness).cloned() else {
        return Err(RunOutcome::Ended {
            status: RunEndStatus::Failed,
            error: Some(format!(
                "harness {} is not enabled on this server",
                harness.as_str()
            )),
        });
    };
    let run_id = request.run_id;
    let started = tokio::time::timeout(
        START_TIMEOUT,
        tokio::task::spawn_blocking(move || {
            adapter.start_turn(request).map(|handle| {
                let owned = owned_process(run_id, handle.process_group);

                (handle, owned)
            })
        }),
    )
    .await;

    match started {
        Ok(Ok(Ok(started))) => Ok(started),
        Ok(Ok(Err(error))) => Err(RunOutcome::Ended {
            status: RunEndStatus::Failed,
            error: Some(error.to_string()),
        }),
        Ok(Err(join)) => Err(RunOutcome::Unknown {
            reason: format!("start_turn panicked: {join}"),
        }),
        Err(_) => Err(RunOutcome::Unknown {
            reason: "start_turn timed out".to_owned(),
        }),
    }
}

pub async fn finish(
    ctx: &Arc<Dispatcher>,
    scope: &RunScope,
    outcome: RunOutcome,
) -> Result<(), OpError> {
    let scope = *scope;

    tracing::info!(run_id = %scope.run_id, ?outcome, "run ended");

    ctx.store
        .write(move |tx| record_end(tx, &scope, outcome))
        .await
}

pub fn outcome_from_end(status: TurnEndStatus, error: Option<String>) -> RunOutcome {
    let status = match status {
        TurnEndStatus::Completed => RunEndStatus::Completed,
        TurnEndStatus::Failed => RunEndStatus::Failed,
        TurnEndStatus::Interrupted => RunEndStatus::Interrupted,
        TurnEndStatus::Unknown => {
            return RunOutcome::Unknown {
                reason: error.unwrap_or("adapter reported an unknown outcome".to_owned()),
            };
        }
    };

    RunOutcome::Ended { status, error }
}

pub fn closed_outcome(saw_anything: bool) -> RunOutcome {
    let reason = "adapter closed its events without Ended".to_owned();

    if saw_anything {
        return RunOutcome::Ended {
            status: RunEndStatus::Failed,
            error: Some(reason),
        };
    }

    RunOutcome::Unknown { reason }
}
