use std::sync::Arc;
use std::time::Duration;

use markhor_adapter_fake::Point;
use markhor_contract::command::CommandKind;
use markhor_contract::ids::ScheduleRunId;
use markhor_contract::schedule_plan::ScheduleTarget;

use crate::command::submit::accept;
use crate::command::text::text_command;
use crate::command::wake::wake;
use crate::journal::append::now as stamp_now;
use crate::op_error::OpError;
use crate::queue::state::{paused_reason, resume_queue};
use crate::schedule::claim::Claim;
use crate::schedule::guard_facts::moved_on;
use crate::schedule::ids::{click_command_id, run_command_id};
use crate::schedule::notice::send_notice;
use crate::schedule::send_chat::make_chat;
use crate::schedule::settle::{fail_run, mark_queued};
use crate::server_app::App;

/* a resume lifts only the limit pause */
const LIMIT_PAUSE: &str = "run failed";
/* a send after the claim re-checks the chat */
const MOVED_ON: &str = "chat moved on";
const RETRY_PAUSE: Duration = Duration::from_secs(2);

pub async fn send_claimed(app: Arc<App>, claim: Claim) {
    app.barriers.reach(Point::AfterScheduleClaim).await;

    let run_id = claim.run.run_id;

    let delivered = crate::schedule::send_retry::retry_send(&app.shutdown, RETRY_PAUSE, || {
        deliver_retryable(&app, &claim)
    })
    .await;

    match delivered {
        Ok(()) => {}
        Err(OpError::Rejected { message, .. }) => {
            tracing::info!(%run_id, %message, "scheduled run not sent");
            fail(&app, &claim, &message).await;
        }
        Err(OpError::Persistence(error)) => {
            tracing::error!(%run_id, %error, "scheduled send unconfirmed; boot will retry it");
            mark_unconfirmed(&app, run_id).await;
        }
    }
}

async fn mark_unconfirmed(app: &App, run_id: ScheduleRunId) {
    let marked = app
        .store
        .write(move |tx| crate::schedule::pending::mark_unconfirmed(tx, run_id))
        .await;

    if let Err(error) = marked {
        tracing::error!(%run_id, %error, "cannot mark a scheduled send unconfirmed");
    }
}

async fn fail(app: &App, claim: &Claim, message: &str) {
    let run_id: ScheduleRunId = claim.run.run_id;
    let reason = message.to_owned();

    let failed = app
        .store
        .write(move |tx| fail_run(tx, run_id, &reason))
        .await;

    match failed {
        Ok(true) => send_notice(app, claim, &format!("Failed: {message}")).await,
        Ok(false) => {}
        Err(error) => tracing::error!(%run_id, %error, "cannot record a failed scheduled run"),
    }
}

/* every step repeats safely: ids are derived */
async fn deliver(app: &Arc<App>, claim: &Claim) -> Result<(), OpError> {
    let task = &claim.task;

    let conversation = match &task.target {
        ScheduleTarget::Chat { conversation_id } => *conversation_id,
        ScheduleTarget::NewChat { .. } => make_chat(app, claim).await?,
    };

    let command_id = match claim.run.operation {
        Some(operation) => click_command_id(task.task_id, operation),
        None => run_command_id(task.task_id, claim.run.due_at),
    };

    let body = text_command(command_id, CommandKind::QueueNext, task.prompt.clone());
    let meta = app.store.meta();
    let adapters = app.submit.adapters.clone();
    let (scheduler, active_runs) = (app.submit.scheduler.clone(), app.submit.active_runs.clone());
    let (run_id, lifts_pause) = (claim.run.run_id, task.moved_on_seq.is_some());
    let task = task.clone();

    app.folder_locks
        .admit_send(
            &app.store,
            conversation,
            Some(command_id),
            app.store.write_then(
                move |tx| {
                    if moved_on(tx, &task, &conversation.to_string())? {
                        return Err(OpError::invalid(MOVED_ON));
                    }

                    if lifts_pause
                        && paused_reason(tx, conversation)?.as_deref() == Some(LIMIT_PAUSE)
                    {
                        resume_queue(tx, meta, &stamp_now(tx)?, conversation, "scheduled resume")?;
                    }

                    let accepted = accept(tx, meta, &adapters, conversation, &body)?;

                    mark_queued(tx, run_id, command_id, conversation)?;

                    Ok(accepted)
                },
                move |accepted| wake(&accepted.wake, &scheduler, &active_runs),
            ),
        )
        .await?
        .map(|_| ())
}

async fn deliver_retryable(app: &Arc<App>, claim: &Claim) -> Result<(), OpError> {
    let result = deliver(app, claim).await;

    if result
        .as_ref()
        .is_err_and(|error| error.code() == markhor_contract::reply::ErrorCode::GitBusy)
    {
        let run = claim.run.run_id;
        let now = crate::schedule::timer::clock_now(app)?;
        let notice = app
            .store
            .write(move |tx| {
                crate::schedule::pending::mark_folder_busy(tx, run)?;
                expiry_notice(tx, run, now)
            })
            .await?;

        if let Some(body) = notice {
            send_notice(app, claim, body).await;

            return Err(OpError::invalid("late catch-up expired"));
        }
    }

    result
}

/* the failure path cannot notice: the run is already missed */
pub(super) fn expiry_notice(
    conn: &rusqlite::Connection,
    run: ScheduleRunId,
    now: i64,
) -> Result<Option<&'static str>, OpError> {
    let expired = crate::schedule::pending::expire_if_overdue(conn, run, now)?;

    Ok(expired.then_some("Missed: late catch-up expired"))
}
