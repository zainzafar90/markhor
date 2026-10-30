use markhor_contract::event::Event;
use markhor_contract::ids::ConversationId;
use markhor_contract::reply::ErrorCode;
use markhor_contract::rewind::{RewindStateReply, RewindUndone};
use rusqlite::Connection;
use uuid::Uuid;

use crate::handoff::rewind_apply::on_undone;
use crate::journal::append::{NewEvent, append, now};
use crate::op_error::OpError;
use crate::rewind::cut::write_cut;
use crate::rewind::hide::unhide;
use crate::rewind::rows::{RewindRow, find_rewind, latest_active, set_state, state_of};
use crate::rewind::service::Rewinds;
use crate::rewind::turns::refuse_if_running;
use crate::search::read::ensure_conversation;
use crate::transfer::moves::refuse_if_leaving;

/* the one write; live undo and rebuild both end here */
pub fn apply_undone(conn: &Connection, row: &RewindRow) -> Result<(), OpError> {
    unhide(conn, &row.rewind_id.to_string())?;
    write_cut(conn, row.conversation_id, row.prior_cut.as_ref())?;
    on_undone(conn, row)?;

    set_state(conn, row.rewind_id, "undone")
}

pub async fn undo(
    rewinds: &Rewinds,
    chat: ConversationId,
    rewind_id: Uuid,
) -> Result<RewindUndone, OpError> {
    let meta = rewinds.store.meta();
    let row = rewinds
        .store
        .read(move |conn| {
            ensure_conversation(conn, chat)?;

            find_rewind(conn, rewind_id)
        })
        .await?
        .filter(|row| row.conversation_id == chat)
        .ok_or_else(|| OpError::not_found("no such rewind in this chat"))?;
    let undone = |replayed| RewindUndone {
        environment_id: meta.environment_id,
        replayed,
        rewind_id,
        files_restored: row.files_restored,
    };

    if row.state == "undone" {
        return Ok(undone(true));
    }

    let _hold = rewinds.hold(chat).await?;

    require_latest(rewinds, chat, &row).await?;

    if row.restore_id.is_some() {
        rewinds
            .checkpoints
            .undo(chat, rewind_id, &rewinds.barriers)
            .await?;

        return Ok(undone(false));
    }

    let stored = row.clone();

    rewinds
        .store
        .write(move |tx| {
            refuse_if_leaving(tx, chat)?;
            refuse_if_running(tx, chat)?;
            apply_undone(tx, &stored)?;
            append(
                tx,
                meta,
                &now(tx)?,
                NewEvent {
                    conversation_id: chat,
                    run_id: None,
                    command_id: None,
                    event: Event::ConversationRewindUndone { rewind_id },
                },
            )
            .map(|_| ())
        })
        .await?;

    Ok(undone(false))
}

/* sealed by a turn, or buried under a newer rewind */
async fn require_latest(
    rewinds: &Rewinds,
    chat: ConversationId,
    row: &RewindRow,
) -> Result<(), OpError> {
    let latest = rewinds
        .store
        .read(move |conn| latest_active(conn, chat))
        .await?;

    if latest.is_some_and(|latest| latest.rewind_id == row.rewind_id) {
        return Ok(());
    }

    Err(OpError::rejected(
        ErrorCode::RewindStale,
        "A message was sent since, so this can't be undone",
    ))
}

pub async fn current_state(
    rewinds: &Rewinds,
    chat: ConversationId,
) -> Result<RewindStateReply, OpError> {
    let meta = rewinds.store.meta();

    rewinds
        .store
        .read(move |conn| {
            ensure_conversation(conn, chat)?;

            Ok(RewindStateReply {
                environment_id: meta.environment_id,
                rewind: latest_active(conn, chat)?.as_ref().map(state_of),
            })
        })
        .await
}
