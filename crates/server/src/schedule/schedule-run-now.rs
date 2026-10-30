use markhor_contract::ids::ScheduleTaskId;
use uuid::Uuid;

use crate::op_error::OpError;
use crate::schedule::claim::{Claim, claim_manual};
use crate::store::handle::Store;

/* the launch runs in the commit's own task, so a dropped request cannot strand the claim */
pub async fn claim_then_launch(
    store: &Store,
    task_id: ScheduleTaskId,
    now: i64,
    operation: Uuid,
    launch: impl FnOnce(&Claim) + Send + 'static,
) -> Result<Claim, OpError> {
    store
        .write_then(
            move |tx| claim_manual(tx, task_id, now, operation),
            move |claim| launch(claim),
        )
        .await
}
