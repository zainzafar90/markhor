use std::sync::Arc;
use std::time::Duration;

use markhor_contract::adapter::{AdapterError, TurnRequest};
use markhor_contract::ids::RunId;
use tokio::sync::oneshot;
use tokio::time::timeout;

use crate::agent_process::Agent;
use crate::launch::spawn_agent;
use crate::session_lost::Respawn;

pub type ProcessOwner =
    Arc<dyn Fn(RunId, u32) -> oneshot::Receiver<Result<(), String>> + Send + Sync>;

const OWNERSHIP_DEADLINE: Duration = Duration::from_secs(10);

/* a mode-drift replacement of the same run */
pub async fn owned_restart(
    owner: Option<&ProcessOwner>,
    respawn: &Respawn,
    request: &TurnRequest,
) -> Result<Agent, AdapterError> {
    let Some(owner) = owner else {
        return Err(AdapterError::Spawn(
            "replacement process has no durable owner".into(),
        ));
    };
    let respawn = respawn.clone();
    let run_id = request.run_id;
    let request = request.clone();
    let agent = tokio::task::spawn_blocking(move || {
        spawn_agent(&respawn.binary, &request, respawn.config_root.as_deref())
    })
    .await
    .map_err(|error| AdapterError::Spawn(format!("replacement start failed: {error}")))??;
    let Some(group) = agent.leader() else {
        return Err(AdapterError::Spawn(
            "replacement process has no group".into(),
        ));
    };

    /* no replacement prompt before durable acknowledgment */
    acknowledged(owner, run_id, group).await?;

    Ok(agent)
}

/* a cold start's prompt waits for the same acknowledgment */
pub async fn owned_start(
    owner: &ProcessOwner,
    run_id: RunId,
    agent: &Agent,
) -> Result<(), AdapterError> {
    let Some(group) = agent.leader() else {
        return Err(AdapterError::Spawn("agent process has no group".into()));
    };

    acknowledged(owner, run_id, group).await
}

async fn acknowledged(owner: &ProcessOwner, run_id: RunId, group: u32) -> Result<(), AdapterError> {
    match timeout(OWNERSHIP_DEADLINE, owner(run_id, group)).await {
        Ok(Ok(Ok(()))) => Ok(()),
        Ok(Ok(Err(error))) => Err(AdapterError::Spawn(error)),
        _ => Err(AdapterError::Spawn(
            "process ownership was not confirmed".into(),
        )),
    }
}
