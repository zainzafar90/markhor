use markhor_contract::ids::{ConversationId, RunId};
use markhor_contract::reply::ErrorCode;
use markhor_contract::rewind::{ChatChoice, FilesChoice, RewindPreview, RewindPreviewRequest};
use rusqlite::{Connection, OptionalExtension, params};

use crate::op_error::OpError;
use crate::rewind::plan::{CutPlan, plan_cut, read_facts};
use crate::rewind::service::Rewinds;
use crate::search::read::ensure_conversation;

/* what each choice would do, and why one is off */
pub async fn preview(
    rewinds: &Rewinds,
    chat: ConversationId,
    request: RewindPreviewRequest,
) -> Result<RewindPreview, OpError> {
    let block = request.block_id;
    let facts = rewinds
        .store
        .read(move |conn| {
            ensure_conversation(conn, chat)?;

            read_facts(conn, chat, &block)
        })
        .await?;
    let (cut, files) = tokio::join!(
        plan_cut(rewinds, &facts),
        files_choice(rewinds, chat, facts.turn.run_id)
    );
    let chat_choice = match cut {
        CutPlan::Ready(_) | CutPlan::Untouched => ChatChoice::Available,
        CutPlan::Unavailable(reason) => ChatChoice::Unavailable { reason },
    };
    let files = files?;

    Ok(RewindPreview {
        environment_id: rewinds.store.meta().environment_id,
        run_id: facts.turn.run_id,
        ordinal: facts.turn.ordinal,
        turns: facts.turns,
        chat: chat_choice,
        files,
    })
}

async fn files_choice(
    rewinds: &Rewinds,
    chat: ConversationId,
    run: RunId,
) -> Result<FilesChoice, OpError> {
    match rewinds.checkpoints.preview(chat, run).await {
        Ok((files, skipped)) => Ok(FilesChoice::Available { files, skipped }),
        Err(OpError::Rejected {
            code: ErrorCode::NotFound | ErrorCode::CheckpointUnavailable | ErrorCode::PathNotFound,
            message,
            ..
        }) => {
            let reason = rewinds
                .store
                .read(move |conn| why_not_saved(conn, run))
                .await?
                .unwrap_or(message);

            Ok(FilesChoice::Unavailable { reason })
        }
        Err(other) => Err(other),
    }
}

/* the start checkpoint says why; the restore error only says no */
fn why_not_saved(conn: &mut Connection, run: RunId) -> Result<Option<String>, OpError> {
    let reason: Option<Option<String>> = conn
        .query_row(
            "SELECT reason FROM checkpoints WHERE run_id = ?1 AND kind = 'start'",
            params![run.to_string()],
            |row| row.get(0),
        )
        .optional()?;
    let text = match reason.flatten().as_deref() {
        Some("not_git") => "This folder isn't a git repository",
        Some("no_project") => "This chat isn't in a project",
        Some("timed_out") => "Saving files for this turn timed out",
        Some("too_big") => "This folder was too big to save",
        Some("failed") => "Saving files for this turn failed",
        _ => return Ok(None),
    };

    Ok(Some(text.to_owned()))
}
