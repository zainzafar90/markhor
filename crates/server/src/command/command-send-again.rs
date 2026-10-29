use rusqlite::{Connection, Transaction, params};
use zenro_contract::command::{CommandKind, CommandSettings, CommandStatus, SubmitCommand};
use zenro_contract::event::ResolveAction;
use zenro_contract::ids::{AttachmentId, CommandId, ConversationId};
use zenro_contract::write::SendAgainReply;

use crate::command::derived_id::uuid_from_digest;
use crate::command::receipt::{find_receipt, parse_uuid};
use crate::command::resolve::apply_resolve;
use crate::command::submit::{SubmitContext, accept};
use crate::command::wake::{Wake, wake};
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::queue::state::{COMMAND_RESOLVED, paused_reason, resume_queue};
use crate::store::open::EnvironmentMeta;

/* the stored resolution is a cancel; the derived receipt marks the send again */
const RESOLUTION: &str = "cancel";
const AFTER_UNKNOWN: &[u8] = b"zenro-send-again";
const AFTER_FAILED: &[u8] = b"zenro-retry-failed";

struct Original {
    conversation_id: ConversationId,
    text: String,
    model: Option<String>,
    status: CommandStatus,
    resolution: Option<String>,
}

struct Plan {
    derived: CommandId,
    cancel_original: bool,
}

fn derive(domain: &[u8], original: CommandId) -> CommandId {
    CommandId(uuid_from_digest(domain, &[original.0.as_bytes()]))
}

fn plan(
    original: CommandId,
    status: CommandStatus,
    resolution: Option<&str>,
) -> Result<Plan, OpError> {
    match (status, resolution) {
        (CommandStatus::DispatchUnknown, _) => Ok(Plan {
            derived: derive(AFTER_UNKNOWN, original),
            cancel_original: true,
        }),
        (CommandStatus::Cancelled, Some(RESOLUTION)) => Ok(Plan {
            derived: derive(AFTER_UNKNOWN, original),
            cancel_original: false,
        }),
        (CommandStatus::Failed | CommandStatus::Interrupted, _) => Ok(Plan {
            derived: derive(AFTER_FAILED, original),
            cancel_original: false,
        }),
        _ => Err(OpError::invalid(
            "send again needs a dispatch_unknown or failed command",
        )),
    }
}

fn load_original(tx: &Connection, command_id: CommandId) -> Result<Original, OpError> {
    let row = tx.query_row(
        "SELECT r.conversation_id, r.text, r.model, s.status, s.resolution
         FROM receipts r JOIN command_states s ON s.command_id = r.command_id
         WHERE r.command_id = ?1 AND r.kind IN ('queue_next', 'steer')",
        params![command_id.to_string()],
        |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, Option<String>>(4)?,
            ))
        },
    );
    let (conversation, text, model, status, resolution) = match row {
        Ok(row) => row,
        Err(rusqlite::Error::QueryReturnedNoRows) => {
            return Err(OpError::not_found("no queued execution with that id"));
        }
        Err(error) => return Err(error.into()),
    };

    Ok(Original {
        conversation_id: ConversationId(parse_uuid(&conversation)?),
        text,
        model,
        status: crate::command::status::parse_status(&status)?,
        resolution,
    })
}

/* frees the files so the new command's own claim takes them */
fn release_attachments(
    tx: &Transaction<'_>,
    command_id: CommandId,
) -> Result<(Vec<AttachmentId>, bool), OpError> {
    let mut statement = tx.prepare(
        "SELECT attachment_id, as_file FROM (
             SELECT attachment_id, position, as_file FROM attachments WHERE command_id = ?1
             UNION ALL
             SELECT attachment_id, position, as_file FROM attachment_links WHERE command_id = ?1
         ) ORDER BY position",
    )?;
    let rows = statement.query_map(params![command_id.to_string()], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, bool>(1)?))
    })?;
    let mut ids = Vec::new();
    let mut as_file = false;

    for row in rows {
        let (id, file) = row?;

        ids.push(AttachmentId(parse_uuid(&id)?));
        as_file |= file;
    }

    tx.execute(
        "UPDATE attachments SET state = 'ready', command_id = NULL, position = NULL, as_file = 0
         WHERE command_id = ?1",
        params![command_id.to_string()],
    )?;
    tx.execute(
        "UPDATE attachment_links SET command_id = NULL, position = NULL, as_file = 0
         WHERE command_id = ?1",
        params![command_id.to_string()],
    )?;

    Ok((ids, as_file))
}

/* a retry is an explicit go-ahead; other pause reasons stay */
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
    let Plan {
        derived,
        cancel_original,
    } = plan(command_id, original.status, original.resolution.as_deref())?;

    if find_receipt(tx, derived)?.is_some() {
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

/* cancel, new command and file hand-over commit as one */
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
