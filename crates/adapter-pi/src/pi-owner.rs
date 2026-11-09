use std::sync::Arc;
use std::time::Duration;

use markhor_contract::ids::RunId;
use tokio::sync::oneshot;
use tokio::time::timeout;

use crate::warm_pi::Agent;

/* same shape as the other adapters' owner */
pub type ProcessOwner =
    Arc<dyn Fn(RunId, u32) -> oneshot::Receiver<Result<(), String>> + Send + Sync>;

const OWNERSHIP_DEADLINE: Duration = Duration::from_secs(10);

/* only a cold agent has a new group to record */
pub async fn recorded(
    agent: &Agent,
    owner: &Option<ProcessOwner>,
    run_id: RunId,
) -> Result<(), String> {
    let (Agent::Cold { group, .. }, Some(owner)) = (agent, owner) else {
        return Ok(());
    };

    owned_start(owner, run_id, group.leader()).await
}

/* no prompt before the group is durably recorded */
async fn owned_start(owner: &ProcessOwner, run_id: RunId, group: u32) -> Result<(), String> {
    match timeout(OWNERSHIP_DEADLINE, owner(run_id, group)).await {
        Ok(Ok(result)) => result,
        _ => Err("process ownership was not confirmed".to_owned()),
    }
}
