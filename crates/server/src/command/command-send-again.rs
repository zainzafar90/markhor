use markhor_contract::command::{CommandKind, CommandSettings, CommandStatus, SubmitCommand};
use markhor_contract::event::ResolveAction;
use markhor_contract::ids::{CommandId, ConversationId};
use markhor_contract::write::SendAgainReply;
use rusqlite::Transaction;

use crate::command::derived_id::{AFTER_FAILED, AFTER_UNKNOWN, derive_command_id};
use crate::command::receipt::find_receipt;
use crate::command::resolve::apply_resolve;
use crate::command::send_again_load::{load_original, release_attachments};
use crate::command::submit::{SubmitContext, accept};
use crate::command::wake::{Wake, wake};
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::queue::state::{COMMAND_RESOLVED, paused_reason, resume_queue};
use crate::store::open::EnvironmentMeta;

/* the resolution check allows only these */
const RESOLUTION: &str = "cancel";

struct Plan {
    derived: CommandId,
    cancel_original: bool,
}

fn plan(
    original: CommandId,
    status: CommandStatus,
    resolution: Option<&str>,
) -> Result<Plan, OpError> {
    match (status, resolution) {
        (CommandStatus::DispatchUnknown, _) => Ok(Plan {
            derived: derive_command_id(AFTER_UNKNOWN, original),
            cancel_original: true,
        }),
        (CommandStatus::Cancelled, Some(RESOLUTION)) => Ok(Plan {
            derived: derive_command_id(AFTER_UNKNOWN, original),
            cancel_original: false,
        }),
        (CommandStatus::Failed | CommandStatus::Interrupted, _) => Ok(Plan {
            derived: derive_command_id(AFTER_FAILED, original),
            cancel_original: false,
        }),
        _ => Err(OpError::invalid(
            "send again needs a dispatch_unknown or failed command",
        )),
    }
}

/* retry resumes only run-end pauses */
fn resume_after_run_end(
    tx: &Transaction<'_>,
    meta: EnvironmentMeta,
    conversation_id: ConversationId,
) -> Result<(), OpError> {
    if !matches!(
        paused_reason(tx, conversation_id)?.as_deref(),
        Some("run failed" | "run interrupted")
    ) {
        return Ok(());
    }

    let at = now(tx)?;

    resume_queue(tx, meta, &at, conversation_id, COMMAND_RESOLVED)?;

    Ok(())
}

struct Outcome {
    derived: CommandId,
    wake: Wake,
}

fn send_again_in(
    tx: &Transaction<'_>,
    meta: EnvironmentMeta,
    adapters: &crate::adapter_select::Adapters,
    command_id: CommandId,
) -> Result<Outcome, OpError> {
    let original = load_original(tx, command_id)?;

    if original.is_steer {
        return Err(OpError::invalid(
            "a steer cannot be sent again; send a new message instead",
        ));
    }

    let Plan {
        derived,
        cancel_original,
    } = plan(command_id, original.status, original.resolution.as_deref())?;

    if find_receipt(tx, derived)?.is_some() {
        /* a retry submitted elsewhere may still wait behind the pause */
        if original.status != CommandStatus::DispatchUnknown {
            resume_after_run_end(tx, meta, original.conversation_id)?;
        }

        return Ok(Outcome {
            derived,
            wake: Wake::Nothing,
        });
    }

    if cancel_original {
        apply_resolve(tx, meta, command_id, ResolveAction::Cancel, RESOLUTION)?;
    } else if original.status == CommandStatus::Cancelled {
        return Err(OpError::invalid(
            "cancelled by hand; send a new message instead",
        ));
    }

    if original.status != CommandStatus::DispatchUnknown {
        resume_after_run_end(tx, meta, original.conversation_id)?;
    }

    let (attachments, images_as_files) = release_attachments(tx, command_id)?;
    let body = SubmitCommand {
        command_id: derived,
        kind: CommandKind::QueueNext,
        text: original.text,
        settings: CommandSettings {
            model: original.model,
        },
        expected_run_id: None,
        expected_environment_id: None,
        attachments,
        images_as_files,
    };
    let accepted = accept(tx, meta, adapters, original.conversation_id, &body)?;

    Ok(Outcome {
        derived,
        wake: accepted.wake,
    })
}

/* all three steps commit as one */
pub async fn send_again(
    ctx: &SubmitContext,
    command_id: CommandId,
) -> Result<SendAgainReply, OpError> {
    let meta = ctx.store.meta();
    let conversation_id = ctx
        .store
        .read(move |conn| load_original(conn, command_id).map(|original| original.conversation_id))
        .await?;
    let adapters = ctx.adapters.clone();
    let scheduler = ctx.scheduler.clone();
    let active_runs = ctx.active_runs.clone();
    let store = ctx.store.clone();

    let outcome = ctx
        .folders
        .admit_send(&ctx.store, conversation_id, None, async move {
            store
                .write_then(
                    move |tx| send_again_in(tx, meta, &adapters, command_id),
                    move |outcome: &Outcome| {
                        scheduler.notify_one();
                        wake(&outcome.wake, &scheduler, &active_runs);
                    },
                )
                .await
        })
        .await??;

    Ok(SendAgainReply {
        command_id: outcome.derived,
        environment_id: meta.environment_id,
    })
}
