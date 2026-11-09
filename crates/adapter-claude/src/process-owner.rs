use std::sync::Arc;
use std::time::Duration;

use markhor_contract::adapter::{AdapterError, TurnRequest};
use markhor_contract::ids::RunId;
use tokio::sync::oneshot;
use tokio::time::timeout;

use crate::agent_process::Agent;
use crate::launch::spawn_agent;
use crate::session_lost::{Respawn, fresh_start};

pub type ProcessOwner =
    Arc<dyn Fn(RunId, u32) -> oneshot::Receiver<Result<(), String>> + Send + Sync>;

const OWNERSHIP_DEADLINE: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Replacement {
    LostSession,
    ModeDrift,
}

pub async fn owned_restart(
    owner: Option<&ProcessOwner>,
    respawn: &Respawn,
    request: &TurnRequest,
    replacement: Replacement,
) -> Result<(TurnRequest, Agent), AdapterError> {
    let Some(owner) = owner else {
        return Err(AdapterError::Spawn(
            "replacement process has no durable owner".into(),
        ));
    };
    let respawn = respawn.clone();
    let request = request.clone();
    let (fresh, agent) = tokio::task::spawn_blocking(move || match replacement {
        Replacement::LostSession => fresh_start(&respawn, &request),
        Replacement::ModeDrift => {
            let agent = spawn_agent(&respawn.binary, &request, respawn.config_root.as_deref())?;

            Ok((request, agent))
        }
    })
    .await
    .map_err(|error| AdapterError::Spawn(format!("replacement start failed: {error}")))??;
    let Some(group) = agent.leader() else {
        return Err(AdapterError::Spawn(
            "replacement process has no group".into(),
        ));
    };

    /* no replacement prompt before durable acknowledgment */
    acknowledged(owner, fresh.run_id, group).await?;

    Ok((fresh, agent))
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
