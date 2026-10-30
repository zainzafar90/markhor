use std::path::{Path, PathBuf};

use markhor_contract::event::Event;
use markhor_contract::ids::{ConversationId, TransferId};
use markhor_contract::reply::ErrorCode;
use markhor_contract::transfer_inbox::FinishMove;
use markhor_contract::transfer_link::{ChatMove, MoveDirection, MoveStage, MovedOut};
use markhor_contract::transfer_manifest::Locked;
use markhor_contract::transfer_steps::SourceFacts;

use crate::conversation::archive::{archived_at, set_archived};
use crate::conversation::create::chat_event;
use crate::journal::append::{append, now};
use crate::op_error::OpError;
use crate::server_app::App;
use crate::transfer::moves::{lock_chat, read_leaving, record_moved, unlock_chat};
use crate::transfer::refusal::refused;
use crate::transfer::source_plan::{Paths, plan_source};

/* one folder per transfer holds its patch and attachments in flight */
pub fn transfer_dir(data_dir: &Path, transfer: TransferId) -> PathBuf {
    data_dir.join("transfers").join(transfer.to_string())
}

pub fn source_paths(data_dir: &Path, transfer: TransferId) -> Paths {
    let root = transfer_dir(data_dir, transfer);

    Paths {
        scratch: root.join("scratch"),
        patch: root.join("patch"),
    }
}

/* a dry run: builds a patch only to measure it, and leaves nothing behind */
pub async fn preview_source(
    app: &App,
    preview: TransferId,
    chat: ConversationId,
) -> Result<SourceFacts, OpError> {
    let paths = source_paths(&app.data_dir, preview);
    let planned = plan_source(app, chat, None, &paths).await;

    remove_transfer_dir(&app.data_dir, preview).await?;

    Ok(planned?.facts)
}

/* the lock is durable before anything is read; the same transfer locks again harmlessly */
pub async fn lock_source(
    app: &App,
    transfer: TransferId,
    chat: ConversationId,
    target_name: &str,
) -> Result<Locked, OpError> {
    let machine = target_name.to_owned();

    app.store
        .write(move |tx| lock_chat(tx, chat, transfer, &machine))
        .await?;

    match plan_and_manifest(app, transfer, chat).await {
        Ok(locked) => Ok(locked),
        Err(error) => {
            unlock_source(app, transfer, chat).await?;

            Err(error)
        }
    }
}

async fn plan_and_manifest(
    app: &App,
    transfer: TransferId,
    chat: ConversationId,
) -> Result<Locked, OpError> {
    let paths = source_paths(&app.data_dir, transfer);
    let planned = plan_source(app, chat, Some(transfer), &paths).await?;

    if !planned.facts.refusals.is_empty() {
        let why: Vec<&str> = planned
            .facts
            .refusals
            .iter()
            .map(|refusal| refusal.message.as_str())
            .collect();

        return Err(refused(&why.join("; ")));
    }

    let manifest = planned.manifest;

    Ok(Locked {
        facts: planned.facts,
        pinned: manifest.pinned,
        snooze: manifest.snooze,
        bookmarks: manifest.bookmarks,
        todos: manifest.todos,
        queued: manifest.queued,
        attachments: manifest.attachments,
    })
}

/* a failed or cancelled move: the chat is exactly as it was */
pub async fn unlock_source(
    app: &App,
    transfer: TransferId,
    chat: ConversationId,
) -> Result<(), OpError> {
    app.store
        .write(move |tx| unlock_chat(tx, chat, transfer).map(|_| ()))
        .await?;

    remove_transfer_dir(&app.data_dir, transfer).await
}

pub async fn remove_transfer_dir(data_dir: &Path, transfer: TransferId) -> Result<(), OpError> {
    match tokio::fs::remove_dir_all(transfer_dir(data_dir, transfer)).await {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(OpError::Persistence(format!("transfer folder: {error}"))),
    }
}

/* the target has committed: archive read-only with a link forward; safe to resend */
pub async fn finish_source(
    app: &App,
    transfer: TransferId,
    chat: ConversationId,
    finish: FinishMove,
) -> Result<(), OpError> {
    let meta = app.store.meta();

    app.store
        .write(move |tx| {
            let Some(link) = read_leaving(tx, chat)? else {
                return Err(OpError::rejected(
                    ErrorCode::ChatMoving,
                    "this chat is not locked for a move",
                ));
            };

            if link.transfer_id != transfer || link.direction != MoveDirection::To {
                return Err(OpError::rejected(
                    ErrorCode::ChatMoving,
                    "another move holds this chat",
                ));
            }

            if link.stage == MoveStage::Moved {
                return Ok(());
            }

            let at = now(tx)?;

            record_moved(
                tx,
                chat,
                &ChatMove {
                    transfer_id: transfer,
                    direction: MoveDirection::To,
                    stage: MoveStage::Moved,
                    machine: finish.target_name.clone(),
                    other_conversation_id: Some(finish.target_conversation_id),
                },
            )?;
            append(
                tx,
                meta,
                &at,
                chat_event(
                    chat,
                    Event::ConversationMovedOut(MovedOut {
                        transfer_id: transfer,
                        target_name: finish.target_name,
                        target_conversation_id: finish.target_conversation_id,
                    }),
                ),
            )?;

            match archived_at(tx, chat)? {
                Some(_) => Ok(()),
                None => set_archived(tx, meta, chat, true),
            }
        })
        .await?;

    remove_transfer_dir(&app.data_dir, transfer).await
}
