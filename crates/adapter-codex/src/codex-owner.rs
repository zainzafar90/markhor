use std::sync::Arc;
use std::time::Duration;

use markhor_contract::adapter::AdapterEvent;
use markhor_contract::ids::RunId;
use tokio::sync::{mpsc, oneshot};
use tokio::time::timeout;

use crate::adapter::Timeouts;
use crate::codex_live::Agent;
use crate::ending::{TurnEnd, send_end};
use crate::group::stop_process;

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
    let (Agent::Spawned(child, _), Some(owner)) = (agent, owner) else {
        return Ok(());
    };

    let group = child.id().ok_or("agent exited at spawn")?;

    owned_start(owner, run_id, group).await
}

/* no prompt before the group is durably recorded */
async fn owned_start(owner: &ProcessOwner, run_id: RunId, group: u32) -> Result<(), String> {
    match timeout(OWNERSHIP_DEADLINE, owner(run_id, group)).await {
        Ok(Ok(result)) => result,
        _ => Err("process ownership was not confirmed".to_owned()),
    }
}

/* the agent is stopped and the turn fails unprompted */
pub async fn refuse_start(
    agent: Agent,
    error: String,
    events: &mpsc::Sender<AdapterEvent>,
    timeouts: &Timeouts,
) {
    if let Agent::Spawned(mut child, group) = agent {
        stop_process(&mut child, group, timeouts).await;

        send_end(events, Some(TurnEnd::failed(error))).await;
    }
}
