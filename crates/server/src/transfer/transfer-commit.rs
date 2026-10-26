use std::path::PathBuf;

use zenro_contract::ids::TransferId;
use zenro_contract::reply::ErrorCode;
use zenro_contract::transfer_inbox::{CommitInbox, InboxState, InboxStatus};
use zenro_contract::transfer_manifest::MovedAttachment;

use crate::journal::append::now;
use crate::op_error::OpError;
use crate::scripts::start::begin_setup;
use crate::server_app::App;
use crate::transfer::commit_blocks::{insert_attachment_rows, move_blocks};
use crate::transfer::commit_chat::{Ctx, create_chat, mark_moved_in};
use crate::transfer::commit_extras::{move_bookmarks, move_marks, move_queue};
use crate::transfer::files::{FileName, staged_path};
use crate::transfer::ids::moved_attachment_id;
use crate::transfer::inbox::{read_inbox, set_state, status_of};
use crate::transfer::inbox_blocks::{clear_rows, staged_count};
use crate::transfer::source_lock::remove_transfer_dir;
use crate::transfer::target_stage::staged_size;

/* every file whole, then into the attachment store under its new id */
async fn place_attachments(
    app: &App,
    tid: TransferId,
    files: &[MovedAttachment],
) -> Result<(), OpError> {
    for file in files {
        let id = file.reference.attachment_id;
        let staged = staged_path(&app.data_dir, tid, FileName::Attachment(id));
        let stored = app.uploads.dir.stored(moved_attachment_id(tid, id));

        if staged_size(&stored)
            .await
            .is_ok_and(|size| size == file.reference.size)
        {
            continue;
        }

        if staged_size(&staged).await.unwrap_or(0) != file.reference.size {
            return Err(OpError::invalid(format!(
                "{} did not arrive whole",
                file.reference.name
            )));
        }

        move_file(staged, stored).await?;
    }

    Ok(())
}

async fn move_file(from: PathBuf, to: PathBuf) -> Result<(), OpError> {
    tokio::task::spawn_blocking(move || std::fs::rename(&from, &to))
        .await
        .map_err(|error| OpError::Persistence(format!("attachment move failed: {error}")))?
        .map_err(|error| OpError::Persistence(format!("attachment move: {error}")))
}

/* the one place the chat appears: all of it or none, journaled in one transaction */
pub async fn commit_inbox(
    app: &App,
    tid: TransferId,
    commit: CommitInbox,
) -> Result<InboxStatus, OpError> {
    let env = app.environment_id();
    let inbox = app
        .store
        .read(move |conn| read_inbox(conn, tid))
        .await?
        .ok_or_else(|| OpError::not_found("this move has not begun here"))?;
    let begin = match (inbox.state, inbox.begin) {
        (InboxState::Committed, _) => {
            return app.store.read(move |conn| status_of(conn, env, tid)).await;
        }
        (InboxState::Applied, Some(begin)) => begin,
        _ => {
            return Err(OpError::rejected(
                ErrorCode::TransferIdConflict,
                "this move cannot commit from its state",
            ));
        }
    };

    place_attachments(app, tid, &begin.locked.attachments).await?;

    let meta = app.store.meta();
    let adapters = app.submit.adapters.clone();
    let data_dir = app.data_dir.clone();
    let scripts = app.scripts.clone();
    let folder = inbox.folder;

    let (status, _) = app
        .store
        .write_then(
            move |tx| {
                if staged_count(tx, tid)? != commit.expected_blocks {
                    return Err(OpError::invalid(
                        "the staged blocks are not the expected count",
                    ));
                }

                if !set_state(tx, tid, &[InboxState::Applied], InboxState::Committed)? {
                    return Err(OpError::rejected(
                        ErrorCode::TransferIdConflict,
                        "this move was settled by another request",
                    ));
                }

                let ctx = Ctx {
                    meta,
                    tid,
                    chat: begin.conversation_id,
                    begin: &begin,
                    folder: folder.as_ref(),
                    data_dir: &data_dir,
                    at: now(tx)?,
                };

                create_chat(tx, &ctx)?;
                insert_attachment_rows(tx, &ctx)?;

                let moved = move_blocks(tx, &ctx)?;

                move_queue(tx, &ctx, &adapters)?;
                mark_moved_in(tx, &ctx, moved.total)?;
                move_bookmarks(tx, &ctx, &moved)?;
                move_marks(tx, &ctx)?;
                clear_rows(tx, tid)?;

                let setup = match ctx.folder {
                    Some(_) => begin_setup(tx, ctx.chat)?,
                    None => None,
                };

                Ok((status_of(tx, meta.environment_id, tid)?, setup))
            },
            move |(_, setup)| {
                if let Some(job) = setup {
                    scripts.launch(job.clone());
                }
            },
        )
        .await?;

    remove_transfer_dir(&app.data_dir, tid).await?;
    tracing::info!(transfer = %tid, "moved chat committed");

    Ok(status)
}
