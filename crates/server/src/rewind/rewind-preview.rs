use markhor_contract::ids::{ConversationId, RunId};
use markhor_contract::reply::ErrorCode;
use markhor_contract::rewind::{ChatChoice, FilesChoice, RewindPreview, RewindPreviewRequest};
use rusqlite::{Connection, OptionalExtension, params};

use crate::checkpoint::rows::chat_project;
use crate::op_error::OpError;
use crate::rewind::plan::read_facts;
use crate::rewind::plan_cut::{CutPlan, plan_cut};
use crate::rewind::service::Rewinds;
use crate::search::read::ensure_conversation;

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
            let (reason, not_applicable) = rewinds
                .store
                .read(move |conn| why_unavailable(conn, chat, run, message))
                .await?;

            Ok(FilesChoice::Unavailable {
                reason,
                not_applicable,
            })
        }
        Err(other) => Err(other),
    }
}

/* no project means no checkpoint rows */
fn why_unavailable(
    conn: &mut Connection,
    chat: ConversationId,
    run: RunId,
    message: String,
) -> Result<(String, bool), OpError> {
    if let Some(saved) = why_not_saved(conn, run)? {
        return Ok(saved);
    }

    if chat_project(conn, chat)?.is_none() {
        return Ok(("This chat isn't in a project".to_owned(), true));
    }

    Ok((message, false))
}

/* start checkpoint says why; restore error says no */
fn why_not_saved(conn: &mut Connection, run: RunId) -> Result<Option<(String, bool)>, OpError> {
    let reason: Option<Option<String>> = conn
        .query_row(
            "SELECT reason FROM checkpoints WHERE run_id = ?1 AND kind = 'start'",
            params![run.to_string()],
            |row| row.get(0),
        )
        .optional()?;
    let (text, not_applicable) = match reason.flatten().as_deref() {
        Some("not_git") => ("This folder isn't a git repository", true),
        Some("no_project") => ("This chat isn't in a project", true),
        Some("timed_out") => ("Saving files for this turn timed out", false),
        Some("too_big") => ("This folder was too big to save", false),
        Some("failed") => ("Saving files for this turn failed", false),
        _ => return Ok(None),
    };

    Ok(Some((text.to_owned(), not_applicable)))
}
