use std::sync::Arc;

use markhor_contract::ids::ConversationId;
use markhor_contract::write::OkReply;
use tokio::sync::Notify;

use crate::journal::append::now;
use crate::op_error::OpError;
use crate::queue::state::{USER_RESUMED, resume_queue};
use crate::store::handle::Store;
use crate::transfer::moves::refuse_if_leaving;

pub async fn resume_conversation_queue(
    store: &Store,
    scheduler: Arc<Notify>,
    conversation_id: ConversationId,
) -> Result<OkReply, OpError> {
    let meta = store.meta();

    store
        .write_then(
            move |tx| {
                refuse_if_leaving(tx, conversation_id)?;

                let at = now(tx)?;

                resume_queue(tx, meta, &at, conversation_id, USER_RESUMED)
            },
            move |_| scheduler.notify_one(),
        )
        .await?;

    Ok(OkReply {
        environment_id: meta.environment_id,
    })
}
