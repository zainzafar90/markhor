use markhor_contract::reply::ErrorCode;
use markhor_contract::transfer::TransferState;
use markhor_contract::transfer_inbox::InboxState;

use crate::op_error::OpError;
use crate::server_app::App;
use crate::transfer::drive::{Halt, finish, record};
use crate::transfer::hub_store::Transfer;
use crate::transfer::machines::machines;
use crate::transfer::step_error::StepError;

/* the move is being undone: the target's copy goes first, then the source unlocks */
pub async fn release(app: &App, transfer: &Transfer) -> Result<(), OpError> {
    let tid = transfer.transfer_id;

    let reason = transfer
        .reason
        .clone()
        .unwrap_or_else(|| "the move was cancelled".to_owned());

    let waiting = |name: &str, error: StepError| {
        format!(
            "Waiting for {name} to finish undoing the move: {}",
            error.message()
        )
    };

    let pair = match machines(app, transfer) {
        Ok(pair) => pair,
        Err(error) => {
            return record(
                app,
                tid,
                TransferState::Unknown,
                Some(format!("cannot undo: {error}")),
            )
            .await;
        }
    };

    if transfer.target_touched {
        let held = pair.target.inbox(tid).await;

        if matches!(&held, Ok(inbox) if inbox.state == InboxState::Committed) {
            return roll_forward(app, transfer).await;
        }

        match pair.target.abort(tid).await {
            Ok(_) => {}
            Err(StepError::Refused {
                code: ErrorCode::TransferIdConflict,
                ..
            }) => return roll_forward(app, transfer).await,
            Err(error) => {
                let why = waiting(pair.target.name(), error);

                return record(app, tid, TransferState::Unknown, Some(why)).await;
            }
        }
    }

    if transfer.lock_sent
        && let Err(error) = pair.source.unlock(tid, transfer.conversation_id).await
    {
        let why = waiting(pair.source.name(), error);

        return record(app, tid, TransferState::Unknown, Some(why)).await;
    }

    record(app, tid, TransferState::Failed, Some(reason)).await
}

/* the target committed first, so the move completes instead */
async fn roll_forward(app: &App, transfer: &Transfer) -> Result<(), OpError> {
    match finish(app, transfer).await {
        Ok(()) => Ok(()),
        Err(Halt::Unknown(why)) | Err(Halt::Failed(why)) => {
            record(app, transfer.transfer_id, TransferState::Unknown, Some(why)).await
        }
        Err(Halt::Cancelled) => Ok(()),
    }
}
