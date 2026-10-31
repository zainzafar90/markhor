use std::sync::Arc;
use std::time::Duration;

use markhor_adapter_fake::Point;
use markhor_contract::command::CommandKind;
use markhor_contract::ids::{ConversationId, ScheduleRunId};
use markhor_contract::schedule_plan::ScheduleTarget;
use markhor_contract::write::CreateConversation;

use crate::command::submit::accept;
use crate::command::text::text_command;
use crate::command::wake::wake;
use crate::conversation::create::{CreateContext, create_conversation};
use crate::conversation::settings::change_settings;
use crate::conversation::settings_picks::settings_from_picks;
use crate::journal::append::now as stamp_now;
use crate::op_error::OpError;
use crate::queue::state::{paused_reason, resume_queue};
use crate::schedule::claim::Claim;
use crate::schedule::guard_facts::moved_on;
use crate::schedule::ids::{
    click_command_id, click_conversation_id, run_command_id, run_conversation_id,
};
use crate::schedule::notice::send_notice;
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
            tracing::error!(%run_id, %error, "scheduled send unconfirmed; boot will settle it");
        }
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

async fn make_chat(app: &Arc<App>, claim: &Claim) -> Result<ConversationId, OpError> {
    let task = &claim.task;

    let ScheduleTarget::NewChat {
        project_id,
        mode,
        harness,
        model,
        effort,
    } = &task.target
    else {
        return Err(OpError::Persistence("task has no chat to make".to_owned()));
    };

    let id = match claim.run.operation {
        Some(operation) => click_conversation_id(task.task_id, operation),
        None => run_conversation_id(task.task_id, claim.run.due_at),
    };

    let ctx = CreateContext {
        store: &app.store,
        data_dir: &app.data_dir,
        adapters: &app.submit.adapters,
        barriers: &app.barriers,
        scripts: &app.scripts,
        worktrees: &app.worktrees,
    };

    let body = CreateConversation {
        conversation_id: id,
        title: Some(task.name.clone()),
        cwd: None,
        harness: *harness,
        project_id: Some(*project_id),
        mode: Some(*mode),
        subagents: None,
        acp_agent: None,
        base: None,
        reuse_worktree: None,
        branch: None,
    };

    create_conversation(&ctx, body).await?;

    if let Some(settings) = settings_from_picks(model.clone(), effort.clone(), None) {
        change_settings(&app.store, id, settings).await?;
    }

    let run_id = claim.run.run_id.to_string();

    app.store
        .write(move |tx| {
            tx.execute(
                "UPDATE schedule_runs SET conversation_id = ?2 WHERE run_id = ?1",
                rusqlite::params![run_id, id.to_string()],
            )?;

            Ok(())
        })
        .await?;

    Ok(id)
}

async fn deliver_retryable(app: &Arc<App>, claim: &Claim) -> Result<(), OpError> {
    let result = deliver(app, claim).await;

    if result
        .as_ref()
        .is_err_and(|error| error.code() == markhor_contract::reply::ErrorCode::GitBusy)
    {
        let run = claim.run.run_id;

        app.store
            .write(move |tx| crate::schedule::pending::mark_folder_busy(tx, run))
            .await?;
    }

    result
}
