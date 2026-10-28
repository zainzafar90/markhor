use std::sync::Arc;

use rusqlite::{Connection, OptionalExtension, params};
use zenro_adapter_fake::Barriers;
use zenro_contract::event::Event;
use zenro_contract::ids::{ConversationId, EnvironmentId};
use zenro_contract::worktree::{RemoveOutcome, Worktree, WorktreeState};
use zenro_contract::write::{ArchiveConversation, ArchiveReply};

use crate::conversation::create::chat_event;
use crate::dispatch::folder_locks::FolderLocks;
use crate::journal::append::{append, now};
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::store::open::EnvironmentMeta;
use crate::transfer::moves::refuse_if_leaving;
use crate::worktree::remove::{Rules, remove_worktree};
use crate::worktree::row::{change_state, live_worktree_of};

/* the archive row is committed; the worktree cleanup after it may fail */
pub struct Archived {
    reply: ArchiveReply,
    worktree: Option<Worktree>,
}

pub async fn archive_conversation(
    store: &Store,
    barriers: &Arc<Barriers>,
    folders: &Arc<FolderLocks>,
    conversation_id: ConversationId,
    body: ArchiveConversation,
) -> Result<ArchiveReply, OpError> {
    let archived = commit_archive(store, conversation_id).await?;

    finish_archive(store, barriers, folders, archived, body).await
}

pub async fn commit_archive(
    store: &Store,
    conversation_id: ConversationId,
) -> Result<Archived, OpError> {
    let meta = store.meta();
    let changed = store
        .write(move |tx| {
            refuse_if_leaving(tx, conversation_id)?;

            if archived_at(tx, conversation_id)?.is_some() {
                return Ok(None);
            }

            set_archived(tx, meta, conversation_id, true)?;

            live_worktree_of(tx, conversation_id).map(Some)
        })
        .await?;
    let Some(worktree) = changed else {
        return Ok(Archived {
            reply: archive_reply(meta.environment_id, conversation_id, true, true),
            worktree: None,
        });
    };

    Ok(Archived {
        reply: archive_reply(meta.environment_id, conversation_id, false, true),
        worktree,
    })
}

/* runs continue; kept active worktrees become abandoned */
pub async fn finish_archive(
    store: &Store,
    barriers: &Arc<Barriers>,
    folders: &Arc<FolderLocks>,
    archived: Archived,
    body: ArchiveConversation,
) -> Result<ArchiveReply, OpError> {
    let Archived {
        mut reply,
        worktree,
    } = archived;
    let Some(worktree) = worktree else {
        return Ok(reply);
    };
    let removal = if body.remove_worktree {
        Some(
            remove_worktree(
                store,
                barriers,
                folders,
                worktree.worktree_id,
                Rules::Manual,
            )
            .await,
        )
    } else {
        None
    };
    let removed = matches!(
        &removal,
        Some(Ok(done)) if done.outcome == RemoveOutcome::Removed
    );

    if !removed && worktree.state == WorktreeState::Active {
        move_state(store, worktree, WorktreeState::Abandoned).await?;
    }

    reply.worktree = removal.transpose()?;

    Ok(reply)
}

pub async fn unarchive_conversation(
    store: &Store,
    conversation_id: ConversationId,
) -> Result<ArchiveReply, OpError> {
    let meta = store.meta();

    store
        .write(move |tx| {
            refuse_if_leaving(tx, conversation_id)?;

            if archived_at(tx, conversation_id)?.is_none() {
                return Ok(archive_reply(
                    meta.environment_id,
                    conversation_id,
                    true,
                    false,
                ));
            }

            set_archived(tx, meta, conversation_id, false)?;

            if let Some(worktree) = live_worktree_of(tx, conversation_id)?
                && worktree.state == WorktreeState::Abandoned
            {
                change_state(tx, meta, &worktree, WorktreeState::Active)?;
            }

            Ok(archive_reply(
                meta.environment_id,
                conversation_id,
                false,
                false,
            ))
        })
        .await
}

async fn move_state(
    store: &Store,
    worktree: Worktree,
    state: WorktreeState,
) -> Result<(), OpError> {
    let meta = store.meta();

    store
        .write(move |tx| change_state(tx, meta, &worktree, state).map(|_| ()))
        .await
}

pub fn archived_at(conn: &Connection, id: ConversationId) -> Result<Option<String>, OpError> {
    let row: Option<Option<String>> = conn
        .query_row(
            "SELECT archived_at FROM conversations WHERE conversation_id = ?1",
            params![id.to_string()],
            |row| row.get(0),
        )
        .optional()?;

    row.ok_or_else(|| OpError::not_found("conversation not found"))
}

pub fn set_archived(
    conn: &Connection,
    meta: EnvironmentMeta,
    id: ConversationId,
    archived: bool,
) -> Result<(), OpError> {
    let at = now(conn)?;
    let (value, event) = if archived {
        (Some(at.as_str()), Event::ConversationArchived {})
    } else {
        (None, Event::ConversationUnarchived {})
    };

    conn.execute(
        "UPDATE conversations SET archived_at = ?2 WHERE conversation_id = ?1",
        params![id.to_string(), value],
    )?;
    append(conn, meta, &at, chat_event(id, event))?;

    Ok(())
}

fn archive_reply(
    environment_id: EnvironmentId,
    conversation_id: ConversationId,
    replayed: bool,
    archived: bool,
) -> ArchiveReply {
    ArchiveReply {
        environment_id,
        replayed,
        conversation_id,
        archived,
        worktree: None,
    }
}
