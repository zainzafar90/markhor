use std::sync::Arc;

use markhor_contract::ids::TransferId;
use markhor_contract::reply::ErrorCode;
use markhor_contract::transfer::{StartTransfer, TransferState, TransferView};

use crate::op_error::OpError;
use crate::server_app::App;
use crate::transfer::drive::drive_once;
use crate::transfer::hub_state::begin_release;
use crate::transfer::hub_store::{Transfer, find_transfer, insert_transfer, view_of};
use crate::transfer::ids::target_chat_id;
use crate::transfer::machines::endpoint_of;
use crate::transfer::refusal::refused;

/* background, so a closed phone doesn't stop it */
pub fn spawn_drive(app: &Arc<App>, tid: TransferId) {
    let Some(guard) = app.transfers.claim(tid) else {
        return;
    };

    let app = app.clone();

    tokio::spawn(async move {
        if let Err(error) = drive_once(&app, tid).await {
            tracing::error!(transfer = %tid, %error, "a move stopped on a store error");
        }

        drop(guard);
    });
}

async fn read_view(app: &App, tid: TransferId, replayed: bool) -> Result<TransferView, OpError> {
    let env = app.environment_id();
    let found = app.store.read(move |conn| find_transfer(conn, tid)).await?;

    found
        .map(|transfer| view_of(env, transfer, replayed))
        .ok_or_else(|| OpError::not_found("no such move"))
}

pub async fn get_transfer(app: &App, tid: TransferId) -> Result<TransferView, OpError> {
    read_view(app, tid, false).await
}

fn same_move(existing: &Transfer, request: &StartTransfer) -> bool {
    existing.conversation_id == request.conversation_id
        && existing.source == request.source
        && existing.target == request.target
        && existing.target_account == request.target_account
}

/* idempotent by transfer id: resend returns first answer */
pub async fn start_transfer(
    app: &Arc<App>,
    request: StartTransfer,
) -> Result<TransferView, OpError> {
    if request.source == request.target {
        return Err(refused("The chat is already on that machine"));
    }

    endpoint_of(app, &request.source)?;
    endpoint_of(app, &request.target)?;

    let tid = request.transfer_id;

    let fresh = Transfer {
        transfer_id: tid,
        conversation_id: request.conversation_id,
        target_conversation_id: target_chat_id(tid),
        source: request.source.clone(),
        target: request.target.clone(),
        target_account: request.target_account,
        state: TransferState::Preflight,
        reason: None,
        target_touched: false,
        lock_sent: false,
        releasing: false,
        updated_at: String::new(),
    };

    let replayed = app
        .store
        .write(move |tx| match find_transfer(tx, tid)? {
            Some(existing) if same_move(&existing, &request) => Ok(true),
            Some(_) => Err(OpError::rejected(
                ErrorCode::TransferIdConflict,
                "transfer_id was already used for another move",
            )),
            None => insert_transfer(tx, &fresh).map(|()| false),
        })
        .await?;

    spawn_drive(app, tid);

    read_view(app, tid, replayed).await
}

/* asks machines again; answer shows on next read */
pub async fn resolve_transfer(app: &Arc<App>, tid: TransferId) -> Result<TransferView, OpError> {
    let view = read_view(app, tid, false).await?;

    if !view.state.is_settled() {
        spawn_drive(app, tid);
    }

    Ok(view)
}

/* undo: target's copy goes, source unlocks; commit stays */
pub async fn cancel_transfer(app: &Arc<App>, tid: TransferId) -> Result<TransferView, OpError> {
    let view = read_view(app, tid, false).await?;

    match view.state {
        TransferState::Committed => {
            return Err(OpError::rejected(
                ErrorCode::TransferIdConflict,
                "the chat has already moved",
            ));
        }
        TransferState::Failed => return Ok(view),
        _ => {}
    }

    app.store
        .write(move |tx| begin_release(tx, tid, "the move was cancelled"))
        .await?;

    spawn_drive(app, tid);

    read_view(app, tid, false).await
}
