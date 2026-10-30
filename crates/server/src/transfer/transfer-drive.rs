use markhor_contract::ids::TransferId;
use markhor_contract::transfer::TransferState;
use markhor_contract::transfer_inbox::{BeginInbox, CommitInbox, FinishMove};

use crate::op_error::OpError;
use crate::server_app::App;
use crate::transfer::copy::{copy_blocks, copy_files};
use crate::transfer::endpoint::Endpoint;
use crate::transfer::hub_state::{begin_release, set_transfer_state, touch_lock, touch_target};
use crate::transfer::hub_store::{Transfer, find_transfer};
use crate::transfer::machines::machines;
use crate::transfer::preflight::preflight;
use crate::transfer::release::release;
use crate::transfer::resume::{Resume, resume_from};
use crate::transfer::step_error::StepError;

/* why a pass stopped: undo the move, or wait for a machine to answer */
pub enum Halt {
    Failed(String),
    Unknown(String),
    /* a cancel arrived; the release path takes over */
    Cancelled,
}

/* before the lock a silent machine means nothing moved; after it the answer is unknown */
pub fn halt(error: StepError, locked: bool) -> Halt {
    match (error.is_unknown(), locked) {
        (true, true) => Halt::Unknown(error.message().to_owned()),
        (true, false) => Halt::Failed(format!("{}; nothing was moved", error.message())),
        (false, _) => Halt::Failed(error.message().to_owned()),
    }
}

pub async fn record(
    app: &App,
    tid: TransferId,
    state: TransferState,
    reason: Option<String>,
) -> Result<(), OpError> {
    app.store
        .write(move |tx| set_transfer_state(tx, tid, state, reason.as_deref()))
        .await
}

async fn recorded(app: &App, tid: TransferId, state: TransferState) -> Result<(), Halt> {
    record(app, tid, state, None)
        .await
        .map_err(|error| Halt::Unknown(format!("could not record progress: {error}")))
}

async fn cancelled(app: &App, tid: TransferId) -> Result<bool, Halt> {
    let found = app
        .store
        .read(move |conn| find_transfer(conn, tid))
        .await
        .map_err(|error| Halt::Unknown(format!("could not read the move: {error}")))?;

    Ok(found.is_none_or(|transfer| transfer.releasing))
}

/* the plans, then every step in order; each is safe to run again */
pub async fn attempt(app: &App, transfer: &Transfer) -> Result<(), Halt> {
    let tid = transfer.transfer_id;
    let chat = transfer.conversation_id;
    let pair = machines(app, transfer).map_err(|error| Halt::Failed(error.to_string()))?;
    let (source, target) = (&pair.source, &pair.target);
    let settled = target
        .inbox(tid)
        .await
        .map_err(|error| halt(error, transfer.state != TransferState::Preflight))?;

    match resume_from(settled.state) {
        Resume::Finish => return finish(app, transfer).await,
        Resume::Cancelled => return Err(Halt::Failed("the move was cancelled".to_owned())),
        Resume::Commit => {
            return commit_applied(app, transfer, target, settled.staged_blocks).await;
        }
        Resume::Copy => {}
    }

    if transfer.state == TransferState::Preflight {
        preflight(&pair, transfer).await?;
    }

    app.store
        .write(move |tx| touch_lock(tx, tid))
        .await
        .map_err(|error| Halt::Unknown(format!("could not record progress: {error}")))?;

    let locked = source
        .lock(tid, chat, target.name())
        .await
        .map_err(|error| halt(error, true))?;

    recorded(app, tid, TransferState::Locked).await?;
    app.store
        .write(move |tx| touch_target(tx, tid))
        .await
        .map_err(|error| Halt::Unknown(format!("could not record progress: {error}")))?;

    let begin = BeginInbox {
        conversation_id: transfer.target_conversation_id,
        source_name: source.name().to_owned(),
        source_conversation_id: chat,
        locked: locked.clone(),
    };

    target
        .begin(tid, begin)
        .await
        .map_err(|error| halt(error, true))?;

    let blocks = copy_blocks(source, target, tid, chat, locked.facts.moves.blocks)
        .await
        .map_err(|error| halt(error, true))?;

    copy_files(source, target, tid, &locked)
        .await
        .map_err(|error| halt(error, true))?;
    target.apply(tid).await.map_err(|error| halt(error, true))?;
    commit_applied(app, transfer, target, blocks).await
}

/* the target holds the whole copy: note it, honour a cancel, commit, settle */
async fn commit_applied(
    app: &App,
    transfer: &Transfer,
    target: &Endpoint<'_>,
    blocks: u64,
) -> Result<(), Halt> {
    let tid = transfer.transfer_id;

    recorded(app, tid, TransferState::Copied).await?;

    if cancelled(app, tid).await? {
        return Err(Halt::Cancelled);
    }

    let commit = CommitInbox {
        expected_blocks: blocks,
    };

    target
        .commit(tid, commit)
        .await
        .map_err(|error| halt(error, true))?;
    finish(app, transfer).await
}

/* the target has committed: archive the source and settle */
pub async fn finish(app: &App, transfer: &Transfer) -> Result<(), Halt> {
    let pair = machines(app, transfer).map_err(|error| Halt::Unknown(error.to_string()))?;
    let finish = FinishMove {
        target_name: pair.target.name().to_owned(),
        target_conversation_id: transfer.target_conversation_id,
    };

    pair.source
        .finish(transfer.transfer_id, transfer.conversation_id, finish)
        .await
        .map_err(|error| Halt::Unknown(format!("the chat moved, but {}", error.message())))?;
    record(app, transfer.transfer_id, TransferState::Committed, None)
        .await
        .map_err(|error| Halt::Unknown(format!("could not record progress: {error}")))
}

/* one pass of the move, then wherever it ended is written down */
pub async fn drive_once(app: &App, tid: TransferId) -> Result<(), OpError> {
    let Some(transfer) = app.store.read(move |conn| find_transfer(conn, tid)).await? else {
        return Ok(());
    };

    if transfer.state.is_settled() {
        return Ok(());
    }

    let ended = match transfer.releasing {
        true => return release(app, &transfer).await,
        false => attempt(app, &transfer).await,
    };

    match ended {
        Ok(()) => Ok(()),
        Err(Halt::Unknown(reason)) => record(app, tid, TransferState::Unknown, Some(reason)).await,
        Err(Halt::Failed(reason)) => {
            app.store
                .write(move |tx| begin_release(tx, tid, &reason))
                .await?;
            release_current(app, tid).await
        }
        Err(Halt::Cancelled) => release_current(app, tid).await,
    }
}

async fn release_current(app: &App, tid: TransferId) -> Result<(), OpError> {
    match app.store.read(move |conn| find_transfer(conn, tid)).await? {
        Some(transfer) => release(app, &transfer).await,
        None => Ok(()),
    }
}
